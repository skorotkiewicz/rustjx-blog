use axum::{
    Extension, Form,
    extract::{DefaultBodyLimit, Path},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Redirect, Response},
    routing::post,
};
use rusqlite::Connection;
use rustjx::{App, Metadata, Page};
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    io,
    path::Path as FilePath,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use subtle::ConstantTimeEq;
use tokio::sync::Semaphore;
use uuid::Uuid;

use crate::{
    posts::{self, ArchiveQuery, PostForm},
    seed,
    settings::{SettingsForm, Site},
};

const YEAR: u64 = 365 * 24 * 60 * 60;
const EDITOR_SECONDS: u64 = 8 * 60 * 60;
const NO_STORE: HeaderValue = HeaderValue::from_static("private, no-store");

#[derive(Clone)]
pub struct Blog(Arc<Inner>);

struct Inner {
    db: Mutex<Connection>,
    gate: Arc<Semaphore>,
    password: Option<[u8; 32]>,
    editor: Mutex<EditorSessions>,
    secure: bool,
}

#[derive(Default)]
struct EditorSessions {
    active: HashMap<[u8; 32], Instant>,
    failures: usize,
    failed_since: Option<Instant>,
}

#[derive(Debug)]
pub struct Error(StatusCode, &'static str);

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        (self.0, [(header::CACHE_CONTROL, NO_STORE)], self.1).into_response()
    }
}

impl Error {
    fn internal(err: impl std::fmt::Display) -> Self {
        eprintln!("Blog operation failed: {err}");
        Self(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Something went wrong. Please try again later.",
        )
    }
    fn bad(message: &'static str) -> Self {
        Self(StatusCode::BAD_REQUEST, message)
    }
    fn missing() -> Self {
        Self(
            StatusCode::NOT_FOUND,
            "This post or comment no longer exists.",
        )
    }
}

type Result<T> = std::result::Result<T, Error>;

impl Blog {
    pub fn open(path: &FilePath, with_seed: bool) -> io::Result<Connection> {
        let mut db = Connection::open(path).map_err(io::Error::other)?;
        db.busy_timeout(Duration::from_secs(3))
            .map_err(io::Error::other)?;
        db.execute_batch("PRAGMA foreign_keys=ON; PRAGMA journal_mode=WAL;")
            .map_err(io::Error::other)?;
        posts::prepare(&mut db).map_err(io::Error::other)?;
        if with_seed {
            seed::once(&mut db).map_err(io::Error::other)?;
        }
        posts::initialize_feature(&db).map_err(io::Error::other)?;
        Ok(db)
    }

    pub fn new(db: Connection, password: Option<&str>, secure: bool) -> Self {
        Self(Arc::new(Inner {
            db: Mutex::new(db),
            gate: Arc::new(Semaphore::new(1)),
            password: password.map(digest),
            editor: Mutex::default(),
            secure,
        }))
    }

    async fn db<T: Send + 'static>(
        &self,
        work: impl FnOnce(&Connection) -> rusqlite::Result<T> + Send + 'static,
    ) -> Result<T> {
        let blog = self.clone();
        let permit =
            tokio::time::timeout(Duration::from_secs(5), self.0.gate.clone().acquire_owned())
                .await
                .map_err(|_| {
                    Error(
                        StatusCode::SERVICE_UNAVAILABLE,
                        "The blog is busy. Please try again.",
                    )
                })?
                .map_err(Error::internal)?;
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            let conn = blog
                .0
                .db
                .lock()
                .map_err(|_| Error::internal("database mutex poisoned"))?;
            work(&conn).map_err(Error::internal)
        })
        .await
        .map_err(Error::internal)?
    }

    fn cookie_name(&self, editor: bool) -> &'static str {
        match (self.0.secure, editor) {
            (true, true) => "__Host-margin_editor",
            (true, false) => "__Host-margin_visitor",
            (false, true) => "margin_editor",
            (false, false) => "margin_visitor",
        }
    }

    fn cookie(&self, headers: &HeaderMap, editor: bool) -> Option<String> {
        let name = self.cookie_name(editor);
        headers
            .get_all(header::COOKIE)
            .iter()
            .filter_map(|v| v.to_str().ok())
            .flat_map(|v| v.split(';').map(str::trim))
            .filter_map(|part| part.split_once('='))
            .find_map(|(key, value)| {
                (key == name && value.len() == 32 && value.bytes().all(|b| b.is_ascii_hexdigit()))
                    .then(|| value.to_owned())
            })
    }

    fn set_cookie(&self, response: &mut Response, editor: bool, value: &str, max_age: u64) {
        let name = self.cookie_name(editor);
        let secure = if self.0.secure { "; Secure" } else { "" };
        let policy = if editor { "Strict" } else { "Lax" };
        let value = format!(
            "{name}={value}; Path=/; Max-Age={max_age}; HttpOnly; SameSite={policy}{secure}"
        );
        response.headers_mut().append(
            header::SET_COOKIE,
            HeaderValue::from_str(&value).expect("valid cookie"),
        );
        response
            .headers_mut()
            .insert(header::CACHE_CONTROL, NO_STORE);
    }

    fn visitor(&self, headers: &HeaderMap) -> (String, bool) {
        self.cookie(headers, false)
            .map_or_else(|| (token(), true), |value| (value, false))
    }

    fn csrf(&self, headers: &HeaderMap, form: &str) -> Result<String> {
        if headers
            .get("sec-fetch-site")
            .is_some_and(|v| v == "cross-site")
        {
            return Err(Error(
                StatusCode::FORBIDDEN,
                "Submit this form from the blog.",
            ));
        }
        match self.cookie(headers, false) {
            Some(visitor) if bool::from(csrf_token(&visitor).as_bytes().ct_eq(form.as_bytes())) => {
                Ok(visitor)
            }
            _ => Err(Error(
                StatusCode::FORBIDDEN,
                "This form has expired. Go back, reload the page, and try again with cookies enabled.",
            )),
        }
    }

    fn is_editor(&self, headers: &HeaderMap) -> bool {
        let Some(key) = self.cookie(headers, true) else {
            return false;
        };
        self.0.editor.lock().is_ok_and(|sessions| {
            sessions
                .active
                .get(&digest(&key))
                .is_some_and(|expires| *expires > Instant::now())
        })
    }

    fn require_editor(&self, headers: &HeaderMap, csrf: &str) -> Result<()> {
        if !self.is_editor(headers) {
            return Err(Error(
                StatusCode::FORBIDDEN,
                "Sign in as the editor to do that.",
            ));
        }
        self.csrf(headers, csrf).map(|_| ())
    }
}

fn digest(text: &str) -> [u8; 32] {
    Sha256::digest(text).into()
}
fn csrf_token(visitor: &str) -> String {
    format!("{:x}", Sha256::digest(format!("margin-form:{visitor}")))
}
fn token() -> String {
    Uuid::new_v4().simple().to_string()
}

fn redirect(path: &str) -> Response {
    ([(header::CACHE_CONTROL, NO_STORE)], Redirect::to(path)).into_response()
}

pub fn mount(app: App) -> App {
    app.api(
        "/api/blog/{slug}/comments",
        post(add_comment).layer(DefaultBodyLimit::max(16 * 1024)),
    )
    .api(
        "/api/blog/{slug}/vote",
        post(vote).layer(DefaultBodyLimit::max(1024)),
    )
    .api(
        "/api/admin/settings",
        post(save_settings).layer(DefaultBodyLimit::max(40 * 1024)),
    )
    .api(
        "/api/editor/login",
        post(login).layer(DefaultBodyLimit::max(4 * 1024)),
    )
    .api(
        "/api/editor/logout",
        post(logout).layer(DefaultBodyLimit::max(1024)),
    )
    .api(
        "/api/editor/topics",
        post(add_topic).layer(DefaultBodyLimit::max(1024)),
    )
    .api(
        "/api/editor/topics/remove",
        post(remove_topic).layer(DefaultBodyLimit::max(1024)),
    )
    .api(
        "/api/editor/publish",
        post(publish).layer(DefaultBodyLimit::max(300 * 1024)),
    )
    .api(
        "/api/editor/posts/{slug}/edit",
        post(edit).layer(DefaultBodyLimit::max(300 * 1024)),
    )
    .api(
        "/api/editor/posts/{slug}/feature",
        post(set_featured).layer(DefaultBodyLimit::max(1024)),
    )
    .api(
        "/api/editor/posts/{slug}/delete",
        post(delete_post).layer(DefaultBodyLimit::max(1024)),
    )
    .api(
        "/api/editor/posts/{slug}/comments/{id}/delete",
        post(delete_comment).layer(DefaultBodyLimit::max(1024)),
    )
}

pub async fn archive(page: Page, blog: Blog, query: ArchiveQuery, home: bool) -> Result<Response> {
    let (archive, topics, site) = blog
        .db(move |db| {
            let site = Site::load(db)?;
            Ok((
                posts::archive(db, query, home, &site)?,
                posts::topics(db)?,
                site,
            ))
        })
        .await?;
    let brand = &site.branding;
    let title = if !home {
        format!("{} — {}", brand.archive_label, brand.name)
    } else if brand.tagline.is_empty() {
        brand.name.clone()
    } else {
        format!("{} — {}", brand.name, brand.tagline)
    };
    Ok(page
        .session_independent()
        .cache_control(NO_STORE)
        .render(
            json!({ "archive": archive, "home": home, "topics": topics, "site": site }),
            Metadata {
                title: Some(title),
                description: (!brand.description.is_empty()).then(|| brand.description.clone()),
                ..Default::default()
            },
        )
        .await)
}

#[derive(Default, Deserialize)]
pub struct DiscussionQuery {
    pub comments: Option<i64>,
    pub focus: Option<i64>,
    pub notice: Option<String>,
}

pub async fn article(
    page: Page,
    blog: Blog,
    slug: String,
    query: DiscussionQuery,
    headers: HeaderMap,
) -> Result<Response> {
    let (visitor, fresh) = blog.visitor(&headers);
    let can_edit = blog.is_editor(&headers);
    let csrf = csrf_token(&visitor);
    let fresh_cookie = fresh.then(|| visitor.clone());
    let (Some(mut discussion), site) = blog
        .db(move |db| {
            let site = Site::load(db)?;
            Ok((
                posts::discussion(db, &slug, &visitor, query.comments, query.focus, &site)?,
                site,
            ))
        })
        .await?
    else {
        return Ok(page.not_found().await);
    };
    let metadata = Metadata {
        title: Some(format!(
            "{} — {}",
            discussion.article.card.title, site.branding.name
        )),
        description: (!discussion.article.card.excerpt.is_empty())
            .then(|| discussion.article.card.excerpt.clone()),
        canonical: Some(format!("/blog/{}", discussion.article.card.slug)),
        ..Default::default()
    };
    let notice = match query.notice.as_deref() {
        Some("commented") => Some("Your comment is live."),
        Some("replied") => Some("Your reply is live."),
        Some("published") => Some("Your note was published."),
        Some("saved") => Some("Changes saved."),
        Some("removed") => Some("Comment removed."),
        _ => None,
    };
    let source = std::mem::take(&mut discussion.article.body);
    let body_html = tokio::task::spawn_blocking(move || crate::markdown::render(&source))
        .await
        .map_err(Error::internal)?;
    let mut response = page.cache_control(NO_STORE).render(json!({ "site": site, "discussion": discussion, "bodyHtml": body_html, "csrf": csrf, "canEdit": can_edit, "notice": notice }), metadata).await;
    if let Some(fresh_cookie) = fresh_cookie {
        // The visitor ID is deliberately not included in the serialized page props.
        blog.set_cookie(&mut response, false, &fresh_cookie, YEAR);
    }
    Ok(response)
}

#[derive(Default, Deserialize)]
pub struct EditorQuery {
    pub post: Option<String>,
    pub page: Option<i64>,
    pub notice: Option<String>,
}

pub async fn editor(
    page: Page,
    blog: Blog,
    query: EditorQuery,
    headers: HeaderMap,
) -> Result<Response> {
    let enabled = blog.0.password.is_some();
    let signed_in = blog.is_editor(&headers);
    let (visitor, fresh) = blog.visitor(&headers);
    let selected = match query.post {
        Some(slug) if signed_in => match blog.db(move |db| posts::article(db, &slug, "")).await? {
            Some(post) => Some(post),
            None => return Ok(page.cache_control(NO_STORE).not_found().await),
        },
        _ => None,
    };
    let list_posts = signed_in && selected.is_none();
    let (site, archive) = blog
        .db(move |db| {
            let site = Site::load(db)?;
            let archive = if list_posts {
                let query = ArchiveQuery {
                    page: query.page,
                    ..Default::default()
                };
                Some(posts::archive(db, query, false, &site)?)
            } else {
                None
            };
            Ok((site, archive))
        })
        .await?;
    let (topics, featured_slug, default_author) = if signed_in {
        blog.db(|db| {
            Ok((
                posts::topics(db)?,
                posts::featured_slug(db)?,
                posts::default_author(db)?,
            ))
        })
        .await?
    } else {
        (Vec::new(), None, String::new())
    };
    let notice = match query.notice.as_deref() {
        Some("login") => Some("That password didn’t match."),
        Some("deleted") => Some("Note deleted."),
        Some("featured") => Some("This note is now featured on the homepage."),
        Some("unfeatured") => Some("This note is no longer featured."),
        _ => None,
    };
    let mut response = page
        .cache_control(NO_STORE)
        .render(
            json!({
                "enabled": enabled, "signedIn": signed_in, "post": selected, "archive": archive,
                "csrf": csrf_token(&visitor), "topics": topics, "notice": notice, "featuredSlug": featured_slug,
                "defaultAuthor": default_author, "site": site,
            }),
            Metadata {
                robots: Some("noindex".into()),
                ..Metadata::title(format!("Editor — {}", site.branding.name))
            },
        )
        .await;
    if fresh && enabled {
        blog.set_cookie(&mut response, false, &visitor, YEAR);
    }
    Ok(response)
}

#[derive(Deserialize)]
pub struct AdminQuery {
    notice: Option<String>,
}

pub async fn admin(
    page: Page,
    blog: Blog,
    query: AdminQuery,
    headers: HeaderMap,
) -> Result<Response> {
    let enabled = blog.0.password.is_some();
    let signed_in = blog.is_editor(&headers);
    let (visitor, fresh) = blog.visitor(&headers);
    let (site, author, topics) = blog
        .db(move |db| {
            Ok((
                Site::load(db)?,
                signed_in.then(|| posts::default_author(db)).transpose()?,
                if signed_in {
                    posts::topic_usage(db)?
                } else {
                    Vec::new()
                },
            ))
        })
        .await?;
    let topic_notice = match query.notice.as_deref() {
        Some("topic-added") => Some("Topic added. You can now select it when writing a note."),
        Some("topic-exists") => Some("That topic already exists."),
        Some("topic-removed") => Some("Topic removed."),
        Some("topic-missing") => Some("That topic no longer exists."),
        Some("topic-in-use") => {
            Some("Move the notes in that topic to another topic before removing it.")
        }
        Some("topic-last") => {
            Some("Keep at least one topic. Add another before removing this one.")
        }
        _ => None,
    };
    let notice = match (signed_in, query.notice.as_deref()) {
        (true, Some("saved")) => Some("Settings saved. Your changes are live."),
        (false, Some("login")) => Some("That password didn’t match."),
        _ => None,
    };
    let mut response = page
        .cache_control(NO_STORE)
        .render(
            json!({"site": site, "defaultAuthor": author, "enabled": enabled, "signedIn": signed_in,
               "notice": notice, "csrf": csrf_token(&visitor), "topics": topics, "topicNotice": topic_notice}),
            Metadata {
                robots: Some("noindex".into()),
                ..Metadata::title(format!("Admin — {}", site.branding.name))
            },
        )
        .await;
    if fresh && enabled {
        blog.set_cookie(&mut response, false, &visitor, YEAR);
    }
    Ok(response)
}

async fn save_settings(
    Extension(blog): Extension<Blog>,
    headers: HeaderMap,
    Form(form): Form<SettingsForm>,
) -> Result<Response> {
    blog.require_editor(&headers, &form.csrf)?;
    let (site, author) = form.validate().map_err(Error::bad)?;
    blog.db(move |db| site.save(db, &author)).await?;
    Ok(redirect("/admin?notice=saved"))
}

#[derive(Deserialize)]
struct CommentForm {
    csrf: String,
    author: String,
    body: String,
    parent: Option<i64>,
}

fn valid_text(value: &str, max: usize) -> bool {
    let value = value.trim();
    !value.is_empty() && value.chars().count() <= max && !value.contains('\0')
}

async fn add_comment(
    Extension(blog): Extension<Blog>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    Form(form): Form<CommentForm>,
) -> Result<Response> {
    blog.csrf(&headers, &form.csrf)?;
    if !valid_text(&form.author, 60) || !valid_text(&form.body, 1200) {
        return Err(Error::bad(
            "Enter a name (1–60 characters) and a comment (1–1200 characters).",
        ));
    }
    if form.parent.is_some_and(|id| id < 1) {
        return Err(Error::bad("Choose a valid comment to reply to."));
    }
    let key = slug.clone();
    let created = blog
        .db(move |db| posts::comment(db, &key, form.author.trim(), form.body.trim(), form.parent))
        .await?;
    let id = match created {
        posts::CommentWrite::Created(id) => id,
        posts::CommentWrite::Missing => return Err(Error::missing()),
        posts::CommentWrite::Closed => {
            return Err(Error(StatusCode::FORBIDDEN, "Comments are closed."));
        }
        posts::CommentWrite::DepthLimit => {
            return Err(Error::bad(
                "This thread has reached the maximum reply depth.",
            ));
        }
    };
    let notice = if form.parent.is_some() {
        "replied"
    } else {
        "commented"
    };
    Ok(redirect(&format!(
        "/blog/{slug}?notice={notice}&focus={id}#comment-{id}"
    )))
}

#[derive(Deserialize)]
struct VoteForm {
    csrf: String,
    value: i64,
    comment: Option<i64>,
    page: Option<i64>,
}

async fn vote(
    Extension(blog): Extension<Blog>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    Form(form): Form<VoteForm>,
) -> Result<Response> {
    let visitor = blog.csrf(&headers, &form.csrf)?;
    if !(-1..=1).contains(&form.value) || form.comment.is_some_and(|id| id < 1) {
        return Err(Error::bad("Choose upvote, downvote, or remove your vote."));
    }
    let key = slug.clone();
    let found = blog
        .db(move |db| {
            let site = Site::load(db)?;
            let enabled = if form.comment.is_some() {
                site.comment_votes
            } else {
                site.post_votes
            };
            if !enabled {
                return Ok(Err(Error(StatusCode::FORBIDDEN, "Voting is disabled.")));
            }
            Ok(Ok(posts::vote(
                db,
                &key,
                form.comment,
                &visitor,
                form.value,
            )?))
        })
        .await??;
    if !found {
        return Err(Error::missing());
    }
    let page = form.page.unwrap_or(1).max(1);
    let target = match form.comment {
        Some(id) => format!("/blog/{slug}?comments={page}&focus={id}#comment-{id}"),
        None => format!("/blog/{slug}?comments={page}#post-vote"),
    };
    Ok(redirect(&target))
}

#[derive(Deserialize)]
struct LoginForm {
    csrf: String,
    password: String,
    destination: Option<String>,
}

async fn login(
    Extension(blog): Extension<Blog>,
    headers: HeaderMap,
    Form(form): Form<LoginForm>,
) -> Result<Response> {
    blog.csrf(&headers, &form.csrf)?;
    let admin = form.destination.as_deref() == Some("admin");
    let expected = blog
        .0
        .password
        .ok_or(Error(StatusCode::FORBIDDEN, "The editor is disabled."))?;
    let mut sessions = blog
        .0
        .editor
        .lock()
        .map_err(|_| Error::internal("editor mutex poisoned"))?;
    let now = Instant::now();
    if sessions
        .failed_since
        .is_some_and(|t| now.duration_since(t) >= Duration::from_secs(60))
    {
        sessions.failures = 0;
        sessions.failed_since = None;
    }
    if sessions.failures >= 10 {
        return Err(Error(
            StatusCode::TOO_MANY_REQUESTS,
            "Too many sign-in attempts. Try again in a minute.",
        ));
    }
    if !bool::from(digest(&form.password).ct_eq(&expected)) {
        sessions.failed_since.get_or_insert(now);
        sessions.failures += 1;
        return Ok(redirect(if admin {
            "/admin?notice=login"
        } else {
            "/editor?notice=login"
        }));
    }
    sessions.active.retain(|_, expiry| *expiry > now);
    if let Some(previous) = blog.cookie(&headers, true) {
        sessions.active.remove(&digest(&previous));
    }
    if sessions.active.len() >= 64
        && let Some(oldest) = sessions
            .active
            .iter()
            .min_by_key(|(_, time)| *time)
            .map(|(key, _)| *key)
    {
        sessions.active.remove(&oldest);
    }
    let session = token();
    sessions
        .active
        .insert(digest(&session), now + Duration::from_secs(EDITOR_SECONDS));
    sessions.failures = 0;
    sessions.failed_since = None;
    let mut response = redirect(if admin { "/admin" } else { "/editor" });
    blog.set_cookie(&mut response, true, &session, EDITOR_SECONDS);
    Ok(response)
}

#[derive(Deserialize)]
struct Protected {
    csrf: String,
}

async fn logout(
    Extension(blog): Extension<Blog>,
    headers: HeaderMap,
    Form(form): Form<Protected>,
) -> Result<Response> {
    blog.csrf(&headers, &form.csrf)?;
    if let Some(session) = blog.cookie(&headers, true) {
        blog.0
            .editor
            .lock()
            .map_err(|_| Error::internal("editor mutex poisoned"))?
            .active
            .remove(&digest(&session));
    }
    let mut response = redirect("/editor");
    blog.set_cookie(&mut response, true, "", 0);
    Ok(response)
}

async fn publish(
    Extension(blog): Extension<Blog>,
    headers: HeaderMap,
    Form(form): Form<PostForm>,
) -> Result<Response> {
    save(blog, headers, form, None).await
}

async fn edit(
    Extension(blog): Extension<Blog>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    Form(form): Form<PostForm>,
) -> Result<Response> {
    save(blog, headers, form, Some(slug)).await
}

async fn save(
    blog: Blog,
    headers: HeaderMap,
    mut form: PostForm,
    existing: Option<String>,
) -> Result<Response> {
    blog.require_editor(&headers, &form.csrf)?;
    if !valid_text(&form.title, 120)
        || !valid_text(&form.body, 20000)
        || !valid_text(&form.author, 60)
    {
        return Err(Error::bad(
            "Check the title, body, and author before saving.",
        ));
    }
    let summary = form.excerpt.trim();
    if !summary.is_empty() && !valid_text(summary, 320) {
        return Err(Error::bad(
            "Keep the optional summary to 320 characters or fewer.",
        ));
    }
    let notice = if existing.is_some() {
        "saved"
    } else {
        "published"
    };
    let slug = blog
        .db(move |db| {
            let Some(topic) = posts::topic_name(db, form.topic.trim())? else {
                return Ok(Err(Error::bad(
                    "Select an existing topic or add one in Admin → Topics first.",
                )));
            };
            form.topic = topic;
            Ok(posts::save(db, existing, form)?.ok_or_else(Error::missing))
        })
        .await??;
    Ok(redirect(&format!("/blog/{slug}?notice={notice}")))
}

#[derive(Deserialize)]
struct TopicForm {
    csrf: String,
    name: String,
}

async fn add_topic(
    Extension(blog): Extension<Blog>,
    headers: HeaderMap,
    Form(form): Form<TopicForm>,
) -> Result<Response> {
    blog.require_editor(&headers, &form.csrf)?;
    if !valid_text(&form.name, 40) || form.name.chars().any(char::is_control) {
        return Err(Error::bad(
            "Use a topic name between 1 and 40 characters, on a single line.",
        ));
    }
    let created = blog
        .db(move |db| posts::add_topic(db, form.name.trim()))
        .await?;
    Ok(redirect(if created {
        "/admin?notice=topic-added#topics"
    } else {
        "/admin?notice=topic-exists#topics"
    }))
}

async fn remove_topic(
    Extension(blog): Extension<Blog>,
    headers: HeaderMap,
    Form(form): Form<TopicForm>,
) -> Result<Response> {
    blog.require_editor(&headers, &form.csrf)?;
    let result = blog
        .db(move |db| posts::remove_topic(db, form.name.trim()))
        .await?;
    let notice = match result {
        posts::TopicRemoval::Removed => "topic-removed",
        posts::TopicRemoval::Missing => "topic-missing",
        posts::TopicRemoval::InUse => "topic-in-use",
        posts::TopicRemoval::Last => "topic-last",
    };
    Ok(redirect(&format!("/admin?notice={notice}#topics")))
}

#[derive(Deserialize)]
struct FeatureForm {
    csrf: String,
    featured: bool,
}

async fn set_featured(
    Extension(blog): Extension<Blog>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    Form(form): Form<FeatureForm>,
) -> Result<Response> {
    blog.require_editor(&headers, &form.csrf)?;
    let key = slug.clone();
    if !blog
        .db(move |db| posts::set_featured(db, &key, form.featured))
        .await?
    {
        return Err(Error::missing());
    }
    let notice = if form.featured {
        "featured"
    } else {
        "unfeatured"
    };
    Ok(redirect(&format!("/editor?post={slug}&notice={notice}")))
}

async fn delete_post(
    Extension(blog): Extension<Blog>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    Form(form): Form<Protected>,
) -> Result<Response> {
    blog.require_editor(&headers, &form.csrf)?;
    if !blog.db(move |db| posts::remove_post(db, &slug)).await? {
        return Err(Error::missing());
    }
    Ok(redirect("/editor?notice=deleted"))
}

#[derive(Deserialize)]
struct DeleteCommentForm {
    csrf: String,
    page: Option<i64>,
}

async fn delete_comment(
    Extension(blog): Extension<Blog>,
    Path((slug, id)): Path<(String, i64)>,
    headers: HeaderMap,
    Form(form): Form<DeleteCommentForm>,
) -> Result<Response> {
    blog.require_editor(&headers, &form.csrf)?;
    let key = slug.clone();
    if !blog
        .db(move |db| posts::remove_comment(db, &key, id))
        .await?
    {
        return Err(Error::missing());
    }
    let page = form.page.unwrap_or(1).max(1);
    Ok(redirect(&format!(
        "/blog/{slug}?comments={page}&notice=removed#discussion"
    )))
}
