use std::io;

use chrono::{SecondsFormat, Utc};
use serde::{Deserialize, Serialize};

use crate::{
    markdown,
    settings::{Settings, Site},
    storage::{Metadata, Post, Store, StoredComment, Threads},
};

pub const MAX_REPLY_DEPTH: i64 = 5;

#[derive(Debug, Deserialize)]
pub struct PostForm {
    pub csrf: String,
    pub title: String,
    #[serde(default)]
    pub excerpt: String,
    pub body: String,
    pub author: String,
    pub topic: String,
}

#[derive(Debug, Serialize)]
pub struct Card {
    pub slug: String,
    pub title: String,
    pub excerpt: String,
    pub author: String,
    pub topic: String,
    pub published_at: String,
    pub minutes: usize,
    pub score: i64,
    pub comment_count: i64,
}

#[derive(Debug, Serialize)]
pub struct Article {
    #[serde(flatten)]
    pub card: Card,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub body: String,
    pub vote: i64,
}

#[derive(Debug, Serialize)]
pub struct Comment {
    pub id: i64,
    pub author: String,
    #[serde(skip)]
    pub body: String,
    #[serde(rename = "bodyHtml", skip_serializing_if = "String::is_empty")]
    body_html: String,
    pub created_at: String,
    pub score: i64,
    pub vote: i64,
    pub deleted: bool,
    pub can_reply: bool,
    pub replies: Vec<Comment>,
}

#[derive(Default, Deserialize)]
pub struct ArchiveQuery {
    #[serde(default)]
    pub topic: String,
    #[serde(default)]
    pub q: String,
    #[serde(default)]
    pub sort: String,
    pub page: Option<i64>,
}

#[derive(Serialize)]
pub struct Archive {
    pub notes: Vec<Card>,
    pub feature: Option<Card>,
    pub topic: String,
    pub q: String,
    pub sort: String,
    pub page: i64,
    pub pages: i64,
    pub count: i64,
}

#[derive(Serialize)]
pub struct Discussion {
    pub article: Article,
    pub comments: Vec<Comment>,
    pub page: i64,
    pub pages: i64,
}

impl Discussion {
    pub fn render_markdown(&mut self) -> String {
        self.comments.iter_mut().for_each(Comment::render_markdown);
        markdown::render(&std::mem::take(&mut self.article.body))
    }
}

impl Comment {
    fn render_markdown(&mut self) {
        if !self.deleted {
            self.body_html = markdown::render_comment(&self.body, self.id);
        }
        self.replies.iter_mut().for_each(Self::render_markdown);
    }
}

fn now() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true)
}

pub fn add_topic(store: &Store, name: &str) -> io::Result<bool> {
    let mut settings = store.settings()?;
    if settings.topic(name).is_some() {
        return Ok(false);
    }
    settings.topics.push(name.into());
    store.save_settings(&settings)?;
    Ok(true)
}

#[derive(Serialize)]
pub struct TopicUsage {
    name: String,
    notes: usize,
}

pub fn topic_usage(store: &Store, topics: Vec<String>) -> io::Result<Vec<TopicUsage>> {
    let posts = store.posts()?;
    Ok(topics
        .into_iter()
        .map(|name| TopicUsage {
            notes: posts
                .iter()
                .filter(|(_, post)| post.meta.topic.eq_ignore_ascii_case(&name))
                .count(),
            name,
        })
        .collect())
}

pub enum TopicRemoval {
    Removed,
    Missing,
    InUse,
    Last,
}

pub fn remove_topic(store: &Store, name: &str) -> io::Result<TopicRemoval> {
    let mut settings = store.settings()?;
    if settings.topic(name).is_none() {
        return Ok(TopicRemoval::Missing);
    }
    if store
        .posts()?
        .iter()
        .any(|(_, p)| p.meta.topic.eq_ignore_ascii_case(name))
    {
        return Ok(TopicRemoval::InUse);
    }
    if settings.topics.len() == 1 {
        return Ok(TopicRemoval::Last);
    }
    settings.topics.retain(|t| !t.eq_ignore_ascii_case(name));
    store.save_settings(&settings)?;
    Ok(TopicRemoval::Removed)
}

pub fn set_featured(store: &Store, slug: &str, featured: bool) -> io::Result<bool> {
    if !store.has_post(slug)? {
        return Ok(false);
    }
    let mut settings = store.settings()?;
    // Unfeaturing an old selection should not clear a more recent selection.
    if featured || settings.featured_slug.as_deref() == Some(slug) {
        settings.featured_slug = featured.then(|| slug.into());
        store.save_settings(&settings)?;
    }
    Ok(true)
}

fn card(slug: String, meta: Metadata, body: &str, threads: &Threads) -> Card {
    Card {
        slug,
        title: meta.title,
        excerpt: meta.excerpt,
        author: meta.author,
        topic: meta.topic,
        published_at: meta.date,
        minutes: body.split_whitespace().count().div_ceil(220).max(1),
        score: threads.post_votes.values().sum(),
        comment_count: threads.comments.iter().map(StoredComment::count).sum(),
    }
}

pub fn archive(
    store: &Store,
    query: ArchiveQuery,
    home: bool,
    settings: &Settings,
) -> io::Result<Archive> {
    let site = &settings.site;
    let topic = settings
        .topic(query.topic.trim())
        .cloned()
        .unwrap_or_default();
    let q: String = query.q.trim().chars().take(100).collect();
    let needle = q.to_ascii_lowercase();
    let top = site.post_votes && query.sort == "top";
    let pin = home && topic.is_empty() && q.is_empty() && !top;
    let mut feature = None;
    let mut notes = Vec::new();
    for (slug, Post { meta, body }) in store.posts()? {
        if !topic.is_empty() && !meta.topic.eq_ignore_ascii_case(&topic) {
            continue;
        }
        if !needle.is_empty()
            && ![&meta.title, &meta.excerpt, &body]
                .iter()
                .any(|s| s.to_ascii_lowercase().contains(&needle))
        {
            continue;
        }
        let threads = store.threads(&slug)?;
        let id = meta.id;
        let note = card(slug, meta, &body, &threads);
        if pin && settings.featured_slug.as_ref() == Some(&note.slug) {
            feature = Some(note);
        } else {
            notes.push((id, note));
        }
    }
    notes.sort_by(|(a_id, a), (b_id, b)| {
        (top.then_some(b.score), &b.published_at, b_id, &b.slug).cmp(&(
            top.then_some(a.score),
            &a.published_at,
            a_id,
            &a.slug,
        ))
    });
    let count = notes.len() as i64;
    let limit = site.notes_per_page as usize;
    let pages = notes.len().div_ceil(limit).max(1) as i64;
    let page = query.page.unwrap_or(1).clamp(1, pages);
    let notes = notes
        .into_iter()
        .skip((page - 1) as usize * limit)
        .take(limit)
        .map(|(_, note)| note)
        .collect();
    Ok(Archive {
        notes,
        feature: (page == 1).then_some(feature).flatten(),
        topic,
        q,
        sort: if top { "top" } else { "latest" }.into(),
        page,
        pages,
        count,
    })
}

fn load_article(
    store: &Store,
    slug: &str,
    visitor: &str,
) -> io::Result<Option<(Article, Threads)>> {
    let Some(Post { meta, body }) = store.post(slug)? else {
        return Ok(None);
    };
    let threads = store.threads(slug)?;
    let article = Article {
        card: card(slug.into(), meta, &body, &threads),
        body,
        vote: threads.post_votes.get(visitor).copied().unwrap_or_default(),
    };
    Ok(Some((article, threads)))
}

pub fn article(store: &Store, slug: &str, visitor: &str) -> io::Result<Option<Article>> {
    Ok(load_article(store, slug, visitor)?.map(|(article, _)| article))
}

impl StoredComment {
    fn count(&self) -> i64 {
        i64::from(!self.deleted) + self.replies.iter().map(Self::count).sum::<i64>()
    }

    fn contains(&self, id: i64) -> bool {
        self.id == id || self.replies.iter().any(|c| c.contains(id))
    }

    fn find(&mut self, id: i64, depth: i64) -> Option<(&mut Self, i64)> {
        if self.id == id {
            return (!self.deleted).then_some((self, depth));
        }
        self.replies.iter_mut().find_map(|c| c.find(id, depth + 1))
    }

    fn render(self, visitor: &str, site: &Site, depth: i64) -> Comment {
        Comment {
            id: self.id,
            author: self.author,
            body: self.body,
            body_html: String::new(),
            created_at: self.created_at,
            deleted: self.deleted,
            can_reply: site.comments_open && !self.deleted && depth < site.reply_depth,
            score: self.votes.values().sum(),
            vote: self.votes.get(visitor).copied().unwrap_or_default(),
            replies: self
                .replies
                .into_iter()
                .map(|c| c.render(visitor, site, depth + 1))
                .collect(),
        }
    }
}

impl Threads {
    fn find(&mut self, id: i64) -> Option<(&mut StoredComment, i64)> {
        self.comments.iter_mut().find_map(|c| c.find(id, 0))
    }
}

pub fn discussion(
    store: &Store,
    slug: &str,
    visitor: &str,
    page: Option<i64>,
    focus: Option<i64>,
    site: &Site,
) -> io::Result<Option<Discussion>> {
    let Some((article, threads)) = load_article(store, slug, visitor)? else {
        return Ok(None);
    };
    let limit = site.threads_per_page as usize;
    let pages = threads.comments.len().div_ceil(limit).max(1) as i64;
    let mut page = page.unwrap_or(1).clamp(1, pages);
    if let Some(id) = focus
        && let Some(index) = threads.comments.iter().position(|c| c.contains(id))
    {
        page = (index / limit + 1) as i64;
    }
    let comments = threads
        .comments
        .into_iter()
        .skip((page - 1) as usize * limit)
        .take(limit)
        .map(|c| c.render(visitor, site, 0))
        .collect();
    Ok(Some(Discussion {
        article,
        comments,
        page,
        pages,
    }))
}

pub enum CommentWrite {
    Created(i64),
    Missing,
    DepthLimit,
    Closed,
}

pub fn comment(
    store: &Store,
    slug: &str,
    author: &str,
    body: &str,
    parent: Option<i64>,
) -> io::Result<CommentWrite> {
    let mut settings = store.settings()?;
    if !settings.site.comments_open {
        return Ok(CommentWrite::Closed);
    }
    if !store.has_post(slug)? {
        return Ok(CommentWrite::Missing);
    }
    let mut threads = store.threads(slug)?;
    let id = settings.last_comment_id + 1;
    let comment = StoredComment {
        id,
        author: author.into(),
        body: body.into(),
        created_at: now(),
        ..Default::default()
    };
    if let Some(parent) = parent {
        let Some((parent, depth)) = threads.find(parent) else {
            return Ok(CommentWrite::Missing);
        };
        if depth >= settings.site.reply_depth {
            return Ok(CommentWrite::DepthLimit);
        }
        parent.replies.push(comment);
    } else {
        threads.comments.insert(0, comment);
    }
    // Reserve globally unique IDs before writing links that use them.
    settings.last_comment_id = id;
    store.save_settings(&settings)?;
    store.save_threads(slug, &threads)?;
    Ok(CommentWrite::Created(id))
}

pub fn vote(
    store: &Store,
    slug: &str,
    comment: Option<i64>,
    visitor: &str,
    value: i64,
) -> io::Result<bool> {
    if !store.has_post(slug)? {
        return Ok(false);
    }
    let mut threads = store.threads(slug)?;
    let votes = if let Some(id) = comment {
        let Some((target, _)) = threads.find(id) else {
            return Ok(false);
        };
        &mut target.votes
    } else {
        &mut threads.post_votes
    };
    if value == 0 {
        votes.remove(visitor);
    } else {
        votes.insert(visitor.into(), value);
    }
    store.save_threads(slug, &threads)?;
    Ok(true)
}

pub fn remove_comment(store: &Store, slug: &str, id: i64) -> io::Result<bool> {
    fn prune(comments: &mut Vec<StoredComment>) {
        comments.retain_mut(|c| {
            prune(&mut c.replies);
            !c.deleted || !c.replies.is_empty()
        });
    }
    if !store.has_post(slug)? {
        return Ok(false);
    }
    let mut threads = store.threads(slug)?;
    let Some((target, _)) = threads.find(id) else {
        return Ok(false);
    };
    target.deleted = true;
    target.author.clear();
    target.body.clear();
    target.votes.clear();
    prune(&mut threads.comments);
    store.save_threads(slug, &threads)?;
    Ok(true)
}

pub fn remove_post(store: &Store, slug: &str) -> io::Result<bool> {
    if !set_featured(store, slug, false)? {
        return Ok(false);
    }
    store.delete(slug)?;
    Ok(true)
}

fn slug_base(title: &str) -> String {
    // slugify emits ASCII, so the byte limit cannot split a character.
    let mut candidate = slug::slugify(title);
    candidate.truncate(72);
    let candidate = candidate.trim_end_matches('-');
    if candidate.is_empty() {
        "note".into()
    } else {
        candidate.into()
    }
}

pub fn save(store: &Store, existing: Option<String>, form: PostForm) -> io::Result<Option<String>> {
    let mut settings = store.settings()?;
    let editing = existing.is_some();
    let (slug, id, date) = if let Some(slug) = existing {
        let Some(post) = store.post(&slug)? else {
            return Ok(None);
        };
        (slug, post.meta.id, post.meta.date)
    } else {
        let base = slug_base(&form.title);
        let mut slug = base.clone();
        let mut suffix = 2;
        while !store.available(&slug)? {
            slug = format!("{base}-{suffix}");
            suffix += 1;
        }
        (slug, settings.last_post_id + 1, now())
    };
    let post = Post {
        meta: Metadata {
            id,
            date,
            title: form.title.trim().into(),
            excerpt: form.excerpt.trim().into(),
            author: form.author.trim().into(),
            topic: form.topic,
        },
        body: form.body.trim().into(),
    };
    if editing {
        store.save_post(&slug, &post)?;
    } else {
        store.create(&slug, &post, &Threads::default())?;
        settings.last_post_id = id;
        settings.default_author = post.meta.author;
        if let Err(e) = store.save_settings(&settings) {
            store.delete(&slug)?;
            return Err(e);
        }
    }
    Ok(Some(slug))
}
