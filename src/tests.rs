use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
    response::Response,
};
use serde_json::Value;
use tower::ServiceExt;

use crate::{Blog, router};

const MEDIA: &str = "application/vnd.rustjx.page+json";
const FEATURE: &str = "/blog/the-quiet-work-of-paying-attention";
const OTHER: &str = "/blog/a-smaller-internet";
const PASSWORD: &str = "a-long-test-password-only";

async fn get(app: &Router, path: &str, cookie: &str, accept: &str) -> Response {
    app.clone()
        .oneshot(
            Request::builder()
                .uri(path)
                .header(header::COOKIE, cookie)
                .header(header::ACCEPT, accept)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap()
}

async fn submit(app: &Router, path: &str, cookie: &str, fields: &[(&str, &str)]) -> Response {
    let body = url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs(fields.iter().copied())
        .finish();
    app.clone()
        .oneshot(
            Request::post(path)
                .header(header::COOKIE, cookie)
                .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap()
}

fn cookie(response: &Response) -> String {
    response
        .headers()
        .get(header::SET_COOKIE)
        .unwrap()
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned()
}

async fn bytes(response: Response) -> axum::body::Bytes {
    to_bytes(response.into_body(), 2_000_000).await.unwrap()
}

async fn props(response: Response) -> Value {
    assert_eq!(response.status(), StatusCode::OK);
    let json: Value = serde_json::from_slice(&bytes(response).await).unwrap();
    // RustJX page navigation returns the same serialized props used for SSR.
    json["props"].clone()
}

#[tokio::test]
async fn journal_reader_and_editor_workflows() {
    let folder = tempfile::tempdir().unwrap();
    let db_path = folder.path().join("blog.sqlite3");
    let app = router(
        Blog::new(Blog::open(&db_path, true).unwrap(), Some(PASSWORD), false),
        "http://127.0.0.1:8080".parse().unwrap(),
    )
    .unwrap();
    let home = get(&app, "/", "", "text/html").await;
    assert_eq!(home.status(), StatusCode::OK);
    let home = bytes(home).await;
    let home = std::str::from_utf8(&home).unwrap();
    assert!(home.contains("The quiet work of paying attention"));
    assert!(home.contains("class=\"note-list\""));
    assert!(!home.contains("type=\"search\""));
    assert!(home.contains("href=\"/blog#archive-search-input\""));
    assert!(!home.contains("<figure") && !home.contains("<img"));
    let home_data = props(get(&app, "/", "", MEDIA).await).await;
    assert_eq!(
        home_data["archive"]["feature"]["slug"],
        FEATURE.trim_start_matches("/blog/")
    );
    assert_eq!(
        get(&app, "/blog/not-a-post", "", "text/html")
            .await
            .status(),
        StatusCode::NOT_FOUND
    );
    let archive_page = bytes(get(&app, "/blog?q=personal", "", "text/html").await).await;
    let archive_page = std::str::from_utf8(&archive_page).unwrap();
    assert_eq!(archive_page.matches("type=\"search\"").count(), 1);
    assert!(archive_page.contains("id=\"archive-search-input\""));
    let search_form = archive_page
        .split("<form ")
        .filter_map(|part| part.split_once('>').map(|(tag, _)| tag))
        .find(|tag| tag.contains("class=\"archive-search-form\""))
        .unwrap();
    assert!(search_form.contains("action=\"/blog#notes\""));
    assert!(archive_page.contains("Search results"));
    let search = props(get(&app, "/blog?topic=Technology&q=personal", "", MEDIA).await).await;
    assert_eq!(search["archive"]["count"], 1);
    assert_eq!(search["archive"]["notes"][0]["slug"], "a-smaller-internet");

    let detail = get(&app, FEATURE, "", MEDIA).await;
    assert_eq!(detail.headers()[header::CACHE_CONTROL], "private, no-store");
    let viewer = cookie(&detail);
    let detail = props(detail).await;
    let csrf = detail["csrf"].as_str().unwrap();
    assert_eq!(detail["discussion"]["article"]["score"], 0);
    assert!(detail["discussion"]["article"].get("art").is_none());
    let second = get(&app, FEATURE, "", MEDIA).await;
    let viewer2 = cookie(&second);
    let session2 = props(second).await;
    let csrf2 = session2["csrf"].as_str().unwrap();
    assert_ne!(csrf, csrf2);

    let comments = format!("{}/comments", FEATURE.replacen("/blog", "/api/blog", 1));
    let vote = format!("{}/vote", FEATURE.replacen("/blog", "/api/blog", 1));
    let resp = submit(
        &app,
        &comments,
        &viewer,
        &[
            ("csrf", csrf2),
            ("author", "A reader"),
            ("body", "Great read"),
        ],
    )
    .await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
    let resp = submit(
        &app,
        &comments,
        &viewer,
        &[("csrf", csrf), ("author", "A reader"), ("body", "   ")],
    )
    .await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    let resp = submit(
        &app,
        &comments,
        &viewer,
        &[
            ("csrf", csrf),
            ("author", "A reader"),
            ("body", "<script>alert(1)</script>"),
        ],
    )
    .await;
    assert_eq!(resp.status(), StatusCode::SEE_OTHER);
    let new = props(get(&app, FEATURE, &viewer, MEDIA).await).await;
    let id = new["discussion"]["comments"][0]["id"]
        .as_i64()
        .unwrap()
        .to_string();
    assert_eq!(new["discussion"]["article"]["comment_count"], 2);
    let html = bytes(get(&app, FEATURE, &viewer, "text/html").await).await;
    let html = std::str::from_utf8(&html).unwrap();
    assert!(!html.contains("<figure") && !html.contains("<img"));
    assert!(!html.contains("<script>alert(1)</script>"));
    assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
    assert!(html.contains(&format!("href=\"{FEATURE}?focus={id}#permalink-{id}\"")));
    assert!(html.contains(&format!("id=\"permalink-{id}\"")));
    for value in ["1", "1", "-1", "0", "1"] {
        let resp = submit(&app, &vote, &viewer, &[("csrf", csrf), ("value", value)]).await;
        assert_eq!(resp.status(), StatusCode::SEE_OTHER);
        let state = props(get(&app, FEATURE, &viewer, MEDIA).await).await;
        assert_eq!(
            state["discussion"]["article"]["vote"],
            value.parse::<i64>().unwrap()
        );
        assert_eq!(
            state["discussion"]["article"]["score"],
            value.parse::<i64>().unwrap()
        );
    }
    let resp = submit(&app, &vote, &viewer2, &[("csrf", csrf2), ("value", "-1")]).await;
    assert_eq!(resp.status(), StatusCode::SEE_OTHER);
    let resp = submit(
        &app,
        &vote,
        &viewer2,
        &[("csrf", csrf2), ("value", "1"), ("comment", &id)],
    )
    .await;
    assert_eq!(resp.status(), StatusCode::SEE_OTHER);
    assert_eq!(
        resp.headers()[header::LOCATION],
        format!("{FEATURE}?comments=1&focus={id}#comment-{id}")
    );
    let resp = submit(
        &app,
        &format!("/api{OTHER}/vote"),
        &viewer2,
        &[("csrf", csrf2), ("value", "1"), ("comment", &id)],
    )
    .await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    let all = props(get(&app, FEATURE, &viewer, MEDIA).await).await;
    assert_eq!(all["discussion"]["article"]["score"], 0);
    assert_eq!(all["discussion"]["comments"][0]["vote"], 0);
    assert_eq!(all["discussion"]["comments"][0]["score"], 1);

    let source = "## Preview\n\nA **bold** word.\n\n```rust\nlet answer = 42;\n```";
    let form = [
        ("title", "Test post!"),
        ("excerpt", "A test summary."),
        ("body", source),
        ("author", "The editor"),
        ("topic", "Rust & Tools"),
        ("csrf", csrf),
    ];
    assert_eq!(
        submit(&app, "/api/editor/publish", &viewer, &form)
            .await
            .status(),
        StatusCode::FORBIDDEN
    );
    let login = submit(
        &app,
        "/api/editor/login",
        &viewer,
        &[("password", PASSWORD), ("csrf", csrf)],
    )
    .await;
    assert_eq!(login.status(), StatusCode::SEE_OTHER);
    let auth = format!("{viewer}; {}", cookie(&login));
    let editor = props(get(&app, "/editor", &auth, MEDIA).await).await;
    assert_eq!(editor["defaultAuthor"], "");
    let topic_form = [("csrf", csrf), ("name", " Rust & Tools ")];
    let topics_url = "/api/editor/topics";
    assert_eq!(
        submit(&app, topics_url, &viewer, &topic_form)
            .await
            .status(),
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        submit(
            &app,
            topics_url,
            &auth,
            &[("csrf", csrf2), ("name", "Other")]
        )
        .await
        .status(),
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        submit(&app, topics_url, &auth, &[("csrf", csrf), ("name", " ")])
            .await
            .status(),
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        submit(&app, "/api/editor/publish", &auth, &form)
            .await
            .status(),
        StatusCode::BAD_REQUEST
    );
    let add_topic = submit(&app, topics_url, &auth, &topic_form).await;
    assert_eq!(add_topic.status(), StatusCode::SEE_OTHER);
    assert_eq!(
        add_topic.headers()[header::LOCATION],
        "/admin?notice=topic-added#topics"
    );
    let duplicate = submit(
        &app,
        topics_url,
        &auth,
        &[("csrf", csrf), ("name", "rust & tools")],
    )
    .await;
    assert_eq!(
        duplicate.headers()[header::LOCATION],
        "/admin?notice=topic-exists#topics"
    );
    let admin = props(get(&app, "/admin?notice=topic-added", &auth, MEDIA).await).await;
    assert!(
        admin["topics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|topic| topic["name"] == "Rust & Tools")
    );
    assert!(admin["topicNotice"].is_string());
    let settings = bytes(get(&app, "/admin", &auth, "text/html").await).await;
    let settings = std::str::from_utf8(&settings).unwrap();
    assert!(settings.contains("action=\"/api/editor/topics\""));
    assert!(settings.contains("aria-label=\"Remove Rust &amp; Tools\""));
    assert!(!settings.contains("aria-label=\"Remove Life\""));
    let editor = bytes(get(&app, "/editor", &auth, "text/html").await).await;
    let editor = std::str::from_utf8(&editor).unwrap();
    assert!(editor.contains("href=\"/admin#topics\""));
    assert!(editor.contains("<option value=\"Rust &amp; Tools\""));
    assert!(!editor.contains("/api/editor/topics"));
    let remove_url = "/api/editor/topics/remove";
    let temporary = [("csrf", csrf), ("name", "Temporary")];
    assert_eq!(
        submit(&app, topics_url, &auth, &temporary).await.status(),
        StatusCode::SEE_OTHER
    );
    assert_eq!(
        submit(&app, remove_url, &viewer, &temporary).await.status(),
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        submit(
            &app,
            remove_url,
            &auth,
            &[("csrf", csrf2), ("name", "Temporary")]
        )
        .await
        .status(),
        StatusCode::FORBIDDEN
    );
    let removed = submit(&app, remove_url, &auth, &temporary).await;
    assert_eq!(
        removed.headers()[header::LOCATION],
        "/admin?notice=topic-removed#topics"
    );
    let archive = props(get(&app, "/blog", "", MEDIA).await).await;
    assert!(
        !archive["topics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|name| name == "Temporary")
    );
    let publish = submit(&app, "/api/editor/publish", &auth, &form).await;
    assert_eq!(publish.status(), StatusCode::SEE_OTHER);
    assert_eq!(
        publish.headers()[header::LOCATION],
        "/blog/test-post?notice=published"
    );
    let editor = props(get(&app, "/editor", &auth, MEDIA).await).await;
    assert_eq!(editor["defaultAuthor"], "The editor");
    let in_use = submit(&app, remove_url, &auth, &topic_form).await;
    assert_eq!(
        in_use.headers()[header::LOCATION],
        "/admin?notice=topic-in-use#topics"
    );
    let original = props(get(&app, "/blog/test-post", "", MEDIA).await).await;
    assert_eq!(
        original["discussion"]["article"]["excerpt"],
        "A test summary."
    );
    let long_summary = "a".repeat(321);
    let mut invalid = form;
    invalid[1].1 = &long_summary;
    assert_eq!(
        submit(&app, "/api/editor/publish", &auth, &invalid)
            .await
            .status(),
        StatusCode::BAD_REQUEST
    );
    let second: Vec<_> = form
        .into_iter()
        .filter(|(name, _)| *name != "excerpt")
        .map(|(name, value)| {
            (
                name,
                if name == "author" {
                    "  Alex Writer  "
                } else {
                    value
                },
            )
        })
        .collect();
    let duplicate = submit(&app, "/api/editor/publish", &auth, &second).await;
    assert_eq!(
        duplicate.headers()[header::LOCATION],
        "/blog/test-post-2?notice=published"
    );
    let without_summary = props(get(&app, "/blog/test-post-2", "", MEDIA).await).await;
    assert_eq!(without_summary["discussion"]["article"]["excerpt"], "");
    let mut edit = form;
    edit[0].1 = "Edited post";
    edit[1].1 = "   ";
    edit[3].1 = "Updated byline";
    let saved = submit(&app, "/api/editor/posts/test-post/edit", &auth, &edit).await;
    assert_eq!(
        saved.headers()[header::LOCATION],
        "/blog/test-post?notice=saved"
    );
    let article = props(get(&app, "/blog/test-post", &auth, MEDIA).await).await;
    assert_eq!(article["discussion"]["article"]["title"], "Edited post");
    assert_eq!(article["discussion"]["article"]["excerpt"], "");
    assert_eq!(article["discussion"]["article"]["author"], "Updated byline");
    let editor_page = bytes(get(&app, "/editor", &auth, "text/html").await).await;
    let editor_page = std::str::from_utf8(&editor_page).unwrap();
    assert!(!editor_page.contains("/api/editor/default-author"));
    assert!(editor_page.contains("Summary (optional)"));
    let summary_field = editor_page
        .split("<textarea ")
        .filter_map(|part| part.split_once('>').map(|(tag, _)| tag))
        .find(|tag| tag.contains("id=\"post-excerpt\""))
        .unwrap();
    assert!(!summary_field.contains("required"));
    let author_field = editor_page
        .split("<input ")
        .filter_map(|part| part.split_once('>').map(|(tag, _)| tag))
        .find(|tag| tag.contains("id=\"post-author\""))
        .unwrap();
    assert!(author_field.contains("value=\"Alex Writer\""));
    assert_eq!(article["canEdit"], true);
    assert!(article["discussion"]["article"].get("body").is_none());
    let rendered = article["bodyHtml"].as_str().unwrap();
    assert!(rendered.contains("<h2>Preview</h2>"));
    assert!(rendered.contains("<strong>bold</strong>") && rendered.contains("hl-keyword"));
    let public = bytes(get(&app, "/blog/test-post", "", "text/html").await).await;
    let public = std::str::from_utf8(&public).unwrap();
    assert!(public.contains("<strong>bold</strong>") && public.contains("<pre><code>"));
    assert!(!public.contains("class=\"article-deck\""));
    assert!(!public.contains("name=\"description\""));
    let editor = props(get(&app, "/editor?post=test-post", &auth, MEDIA).await).await;
    assert_eq!(editor["post"]["body"], source);
    let editor_html = bytes(get(&app, "/editor?post=test-post", &auth, "text/html").await).await;
    let editor_html = std::str::from_utf8(&editor_html).unwrap();
    assert!(editor_html.contains("id=\"body-help\">Write in Markdown.</p>"));
    assert!(
        editor_html.contains("<details class=\"markdown-help\"><summary>Markdown help</summary>")
    );
    let feature = "/api/editor/posts/test-post/feature";
    let feature_second = "/api/editor/posts/test-post-2/feature";
    let pin = [("csrf", csrf), ("featured", "true")];
    let unpin = [("csrf", csrf), ("featured", "false")];
    assert_eq!(
        submit(&app, feature, &viewer, &pin).await.status(),
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        submit(
            &app,
            feature,
            &auth,
            &[("csrf", csrf2), ("featured", "true")]
        )
        .await
        .status(),
        StatusCode::FORBIDDEN
    );
    let update = submit(&app, feature, &auth, &pin).await;
    assert_eq!(update.status(), StatusCode::SEE_OTHER);
    assert_eq!(
        update.headers()[header::LOCATION],
        "/editor?post=test-post&notice=featured"
    );
    let editor = props(get(&app, "/editor?post=test-post", &auth, MEDIA).await).await;
    assert_eq!(editor["featuredSlug"], "test-post");
    let home = props(get(&app, "/", "", MEDIA).await).await;
    assert_eq!(home["archive"]["feature"]["slug"], "test-post");
    assert!(
        !home["archive"]["notes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|note| note["slug"] == "test-post")
    );
    assert_eq!(
        submit(&app, feature_second, &auth, &pin).await.status(),
        StatusCode::SEE_OTHER
    );
    assert_eq!(
        submit(&app, feature, &auth, &unpin).await.status(),
        StatusCode::SEE_OTHER
    );
    let home = props(get(&app, "/", "", MEDIA).await).await;
    assert_eq!(home["archive"]["feature"]["slug"], "test-post-2");
    assert_eq!(
        submit(&app, feature_second, &auth, &unpin).await.status(),
        StatusCode::SEE_OTHER
    );
    let home = props(get(&app, "/", "", MEDIA).await).await;
    assert!(home["archive"]["feature"].is_null());
    assert_eq!(
        submit(&app, feature, &auth, &pin).await.status(),
        StatusCode::SEE_OTHER
    );
    let filtered = props(get(&app, "/blog?topic=rust%20%26%20tools", "", MEDIA).await).await;
    assert_eq!(filtered["archive"]["count"], 2);
    assert_eq!(filtered["archive"]["topic"], "Rust & Tools");
    assert!(
        filtered["topics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|name| name == "Rust & Tools")
    );

    assert_eq!(
        submit(
            &app,
            &format!(
                "/api/editor/posts/{}/comments/{id}/delete",
                FEATURE.trim_start_matches("/blog/")
            ),
            &auth,
            &[("csrf", csrf)]
        )
        .await
        .status(),
        StatusCode::SEE_OTHER
    );
    assert_eq!(
        submit(
            &app,
            "/api/editor/posts/test-post/delete",
            &auth,
            &[("csrf", csrf)]
        )
        .await
        .status(),
        StatusCode::SEE_OTHER
    );
    assert_eq!(
        get(&app, "/blog/test-post", "", MEDIA).await.status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        submit(&app, "/api/editor/logout", &auth, &[("csrf", csrf)])
            .await
            .status(),
        StatusCode::SEE_OTHER
    );
    assert_eq!(
        submit(&app, "/api/editor/publish", &auth, &form)
            .await
            .status(),
        StatusCode::FORBIDDEN
    );

    drop(app);
    let db = Blog::open(&db_path, true).unwrap();
    assert!(
        crate::posts::topics(&db)
            .unwrap()
            .iter()
            .any(|name| name == "Rust & Tools")
    );
    assert_eq!(crate::posts::featured_slug(&db).unwrap(), None);
    let remaining =
        crate::posts::archive(&db, Default::default(), false, &Default::default()).unwrap();
    assert_eq!(remaining.count, 8);
    let discussion = crate::posts::discussion(
        &db,
        FEATURE.trim_start_matches("/blog/"),
        viewer.split_once('=').unwrap().1,
        None,
        None,
        &Default::default(),
    )
    .unwrap()
    .unwrap();
    assert_eq!(discussion.article.vote, 1);
    assert_eq!(discussion.article.card.author, "Ellis Reed");
    assert_eq!(crate::posts::default_author(&db).unwrap(), "Alex Writer");
    assert_eq!(discussion.comments.len(), 1);
    assert_eq!(
        db.query_row("SELECT count(*) FROM comment_votes", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        0
    );
}

#[test]
fn legacy_database_preserves_post_ids_and_discussions() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("legacy.sqlite3");
    let db = rusqlite::Connection::open(&path).unwrap();
    let schema = include_str!("schema.sql");
    let legacy = schema[schema.find("CREATE TABLE IF NOT EXISTS posts").unwrap()..].replace(
        "topic TEXT NOT NULL REFERENCES topics(name) COLLATE NOCASE,",
        "topic TEXT NOT NULL CHECK (topic IN ('Life', 'Craft', 'Culture', 'Technology')), art INTEGER NOT NULL CHECK (art BETWEEN 0 AND 6),",
    ).replace(
        ",\n    parent_id INTEGER REFERENCES comments(id) ON DELETE CASCADE,\n    deleted INTEGER NOT NULL DEFAULT 0 CHECK (deleted IN (0, 1))",
        "",
    );
    db.execute_batch(&legacy).unwrap();
    db.execute_batch("INSERT INTO posts(id,slug,title,excerpt,body,author,topic,art,published_at)
            VALUES (11,'old-post','Old title','Old summary','Old body','Reader','Culture',3,'2025-01-02T03:04:05Z'),
                   (100,'deleted','Deleted','Old summary','Old body','Reader','Culture',3,'2025-01-02T03:04:05Z');
        DELETE FROM posts WHERE id=100;
        INSERT INTO comments(id,post_id,author,body) VALUES (19,11,'Commenter','Still here');
        INSERT INTO post_votes VALUES (11,'visitor',1);
        INSERT INTO comment_votes VALUES (19,'visitor',-1);").unwrap();
    drop(db);
    let db = Blog::open(&path, false).unwrap();
    let legacy_columns = db
        .query_row(
            "SELECT count(*) FROM pragma_table_info('posts') WHERE name='art'",
            [],
            |row| row.get::<_, i64>(0),
        )
        .unwrap();
    assert_eq!(legacy_columns, 0);
    let discussion =
        crate::posts::discussion(&db, "old-post", "visitor", None, None, &Default::default())
            .unwrap()
            .unwrap();
    assert_eq!(discussion.article.card.topic, "Culture");
    assert_eq!(discussion.article.card.published_at, "2025-01-02T03:04:05Z");
    assert_eq!(discussion.article.vote, 1);
    assert_eq!(discussion.comments[0].id, 19);
    assert_eq!(discussion.comments[0].vote, -1);
    assert_eq!(discussion.comments[0].body, "Still here");
    assert!(discussion.comments[0].can_reply);
    assert!(discussion.comments[0].replies.is_empty());
    assert!(matches!(
        crate::posts::comment(&db, "old-post", "Reader", "Reply after upgrade", Some(19)).unwrap(),
        crate::posts::CommentWrite::Created(_)
    ));
    assert!(crate::posts::add_topic(&db, "Rust").unwrap());
    db.execute("INSERT INTO posts(slug,title,excerpt,body,author,topic) VALUES ('new','New','Summary','Body','Author','Rust')", []).unwrap();
    assert_eq!(db.last_insert_rowid(), 101);
    db.execute("DELETE FROM posts WHERE id=11", []).unwrap();
    for table in ["comments", "post_votes", "comment_votes"] {
        assert_eq!(
            db.query_row(&format!("SELECT count(*) FROM {table}"), [], |row| row
                .get::<_, i64>(0))
                .unwrap(),
            0
        );
    }
    drop(db);
    let db = Blog::open(&path, false).unwrap();
    assert_eq!(
        crate::posts::topic_name(&db, "rust").unwrap().as_deref(),
        Some("Rust")
    );
}

#[test]
fn removed_default_topics_do_not_reappear_on_restart() {
    use crate::posts::{TopicRemoval, remove_topic, topics};
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("topics.sqlite3");
    let db = Blog::open(&path, false).unwrap();
    for name in ["Life", "Craft", "Culture"] {
        assert!(matches!(
            remove_topic(&db, name).unwrap(),
            TopicRemoval::Removed
        ));
    }
    assert!(matches!(
        remove_topic(&db, "Technology").unwrap(),
        TopicRemoval::Last
    ));
    drop(db);
    let db = Blog::open(&path, false).unwrap();
    assert_eq!(topics(&db).unwrap(), ["Technology"]);
}

#[tokio::test]
async fn replies_keep_their_thread_page_and_survive_parent_moderation() {
    use crate::posts::{CommentWrite, comment};
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("threaded.sqlite3");
    let db = Blog::open(&path, true).unwrap();
    let slug = OTHER.trim_start_matches("/blog/");
    let CommentWrite::Created(root) = comment(&db, slug, "Root author", "Root body", None).unwrap()
    else {
        panic!("expected root")
    };
    for _ in 0..30 {
        assert!(matches!(
            comment(&db, slug, "Another reader", "Newer thread", None).unwrap(),
            CommentWrite::Created(_)
        ));
    }
    let app = router(
        Blog::new(db, Some(PASSWORD), false),
        "http://127.0.0.1:8080".parse().unwrap(),
    )
    .unwrap();
    let detail = get(&app, OTHER, "", MEDIA).await;
    let viewer = cookie(&detail);
    let initial = props(detail).await;
    let csrf = initial["csrf"].as_str().unwrap();
    assert_eq!(initial["discussion"]["pages"], 2);
    let root_id = root.to_string();
    let form = [
        ("csrf", csrf),
        ("parent", &root_id),
        ("author", "Reply author"),
        ("body", "First reply"),
    ];
    assert_eq!(
        submit(&app, &format!("/api{FEATURE}/comments"), &viewer, &form)
            .await
            .status(),
        StatusCode::NOT_FOUND
    );
    let reply = submit(&app, &format!("/api{OTHER}/comments"), &viewer, &form).await;
    assert_eq!(reply.status(), StatusCode::SEE_OTHER);
    let location = reply.headers()[header::LOCATION].to_str().unwrap();
    assert!(location.contains("notice=replied&focus="));
    let location = location.split_once('#').unwrap().0;
    let thread = props(get(&app, location, &viewer, MEDIA).await).await;
    assert_eq!(thread["discussion"]["page"], 2);
    assert_eq!(thread["discussion"]["comments"][0]["id"], root);
    let mut parent = thread["discussion"]["comments"][0]["replies"][0]["id"]
        .as_i64()
        .unwrap();
    let first_reply = parent;
    for _ in 1..5 {
        let form = [
            ("csrf", csrf),
            ("parent", &parent.to_string()),
            ("author", "Nested reader"),
            ("body", "Nested reply"),
        ];
        let res = submit(&app, &format!("/api{OTHER}/comments"), &viewer, &form).await;
        assert_eq!(res.status(), StatusCode::SEE_OTHER);
        parent = res.headers()[header::LOCATION]
            .to_str()
            .unwrap()
            .split_once("#comment-")
            .unwrap()
            .1
            .parse()
            .unwrap();
    }
    let too_deep = [
        ("csrf", csrf),
        ("parent", &parent.to_string()),
        ("author", "Deep reader"),
        ("body", "Too deep"),
    ];
    assert_eq!(
        submit(&app, &format!("/api{OTHER}/comments"), &viewer, &too_deep)
            .await
            .status(),
        StatusCode::BAD_REQUEST
    );
    let vote = submit(
        &app,
        &format!("/api{OTHER}/vote"),
        &viewer,
        &[
            ("csrf", csrf),
            ("comment", &first_reply.to_string()),
            ("page", "1"),
            ("value", "1"),
        ],
    )
    .await;
    assert_eq!(vote.status(), StatusCode::SEE_OTHER);
    let destination = vote.headers()[header::LOCATION]
        .to_str()
        .unwrap()
        .split_once('#')
        .unwrap()
        .0;
    let updated = props(get(&app, destination, &viewer, MEDIA).await).await;
    assert_eq!(updated["discussion"]["page"], 2);
    assert_eq!(
        updated["discussion"]["comments"][0]["replies"][0]["vote"],
        1
    );
    let html = bytes(get(&app, destination, &viewer, "text/html").await).await;
    let html = std::str::from_utf8(&html).unwrap();
    assert!(html.contains("class=\"comment-replies\"") && html.contains("name=\"parent\""));
    let login = submit(
        &app,
        "/api/editor/login",
        &viewer,
        &[("csrf", csrf), ("password", PASSWORD)],
    )
    .await;
    let auth = format!("{viewer}; {}", cookie(&login));
    let removed = submit(
        &app,
        &format!("/api/editor/posts/{slug}/comments/{root}/delete"),
        &auth,
        &[("csrf", csrf), ("page", "2")],
    )
    .await;
    assert_eq!(removed.status(), StatusCode::SEE_OTHER);
    assert_eq!(
        submit(&app, &format!("/api{OTHER}/comments"), &viewer, &form)
            .await
            .status(),
        StatusCode::NOT_FOUND
    );
    drop(app);
    let db = Blog::open(&path, true).unwrap();
    let persisted = crate::posts::discussion(
        &db,
        slug,
        viewer.split_once('=').unwrap().1,
        None,
        Some(first_reply),
        &Default::default(),
    )
    .unwrap()
    .unwrap();
    assert_eq!(persisted.page, 2);
    assert_eq!(persisted.article.card.comment_count, 35);
    let removed = &persisted.comments[0];
    assert!(
        removed.deleted
            && !removed.can_reply
            && removed.author.is_empty()
            && removed.body.is_empty()
    );
    assert_eq!(removed.replies[0].body, "First reply");
    assert_eq!(removed.replies[0].vote, 1);
    let mut leaf = &removed.replies[0];
    while let Some(next) = leaf.replies.first() {
        leaf = next;
    }
    assert!(!leaf.can_reply);
    assert!(crate::posts::remove_post(&db, slug).unwrap());
    assert_eq!(
        db.query_row("SELECT count(*) FROM comment_votes", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        0
    );
}

#[test]
fn post_slugs_transliterate_prevent_collisions_and_keep_existing_urls() {
    use crate::posts::{PostForm, save};
    let db = Blog::open(std::path::Path::new(":memory:"), false).unwrap();
    let form = |title: &str| PostForm {
        csrf: String::new(),
        title: title.into(),
        excerpt: String::new(),
        body: "A note".into(),
        author: "Writer".into(),
        topic: "Life".into(),
    };
    for (title, expected) in [
        ("ąśćł", "ascl"),
        ("ASCL", "ascl-2"),
        ("Zażółć gęślą", "zazolc-gesla"),
        ("!!!", "note"),
        ("???", "note-2"),
    ] {
        assert_eq!(
            save(&db, None, form(title)).unwrap().as_deref(),
            Some(expected)
        );
    }
    let long = "x".repeat(71);
    assert_eq!(
        save(&db, None, form(&format!("{long} rest")))
            .unwrap()
            .as_deref(),
        Some(long.as_str())
    );
    assert_eq!(
        save(&db, Some("ascl".into()), form("New title"))
            .unwrap()
            .as_deref(),
        Some("ascl")
    );
}

#[tokio::test]
async fn admin_settings_are_protected_persistent_and_applied_to_readers() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("blog.sqlite3");
    let start = || {
        router(
            Blog::new(Blog::open(&path, true).unwrap(), Some(PASSWORD), false),
            "http://127.0.0.1:8080".parse().unwrap(),
        )
        .unwrap()
    };
    let app = start();
    let login_page = get(&app, "/admin", "", MEDIA).await;
    assert_eq!(
        login_page.headers()[header::CACHE_CONTROL],
        "private, no-store"
    );
    let viewer = cookie(&login_page);
    let data = props(login_page).await;
    assert_eq!(data["signedIn"], false);
    let csrf = data["csrf"].as_str().unwrap();
    let login = submit(
        &app,
        "/api/editor/login",
        &viewer,
        &[
            ("csrf", csrf),
            ("password", PASSWORD),
            ("destination", "admin"),
        ],
    )
    .await;
    assert_eq!(login.headers()[header::LOCATION], "/admin");
    let auth = format!("{viewer}; {}", cookie(&login));
    let panel = bytes(get(&app, "/admin", &auth, "text/html").await).await;
    let panel = std::str::from_utf8(&panel).unwrap();
    assert!(panel.contains("action=\"/api/admin/settings\""));
    assert!(
        panel.contains(
            "An independent journal about the things we notice, make, and keep.</textarea>"
        )
    );
    let url = "/api/admin/settings";
    let mut form = [
        ("csrf", csrf),
        ("notes_per_page", "2"),
        ("name", "  Field Journal  "),
        ("mark", "FJ"),
        ("tagline", "Outside"),
        ("description", "Trails & tales"),
        ("intro", "<script>hello</script>"),
        ("archive_intro", "Find a trail"),
        ("archive_title", "All trails"),
        ("home_label", "Start"),
        ("archive_label", "Explore"),
        ("footer", "From the trail"),
        ("accent", "green"),
        ("feature_link", "Read more"),
        ("discussion_label", "Campfire"),
        ("discussion_heading", ""),
        ("comment_prompt", "Join us"),
        ("default_author", "Private byline"),
        ("threads_per_page", "1"),
        ("reply_depth", "0"),
        ("comments_open", "false"),
        ("post_votes", "false"),
        ("comment_votes", "false"),
    ];
    assert_eq!(
        submit(&app, url, &viewer, &form).await.status(),
        StatusCode::FORBIDDEN
    );
    form[0].1 = "expired";
    assert_eq!(
        submit(&app, url, &auth, &form).await.status(),
        StatusCode::FORBIDDEN
    );
    form[0].1 = csrf;
    form[1].1 = "0";
    assert_eq!(
        submit(&app, url, &auth, &form).await.status(),
        StatusCode::BAD_REQUEST
    );
    form[1].1 = "2";
    assert_eq!(
        props(get(&app, "/editor", &auth, MEDIA).await).await["defaultAuthor"],
        ""
    );
    assert_eq!(
        submit(&app, url, &auth, &form).await.status(),
        StatusCode::SEE_OTHER
    );
    let html = bytes(get(&app, FEATURE, &viewer, "text/html").await).await;
    let html = std::str::from_utf8(&html).unwrap();
    assert!(html.contains("class=\"eyebrow\">Campfire</h2>"));
    assert!(!html.contains(">Discussion</h2>"));
    form.iter_mut()
        .find(|field| field.0 == "discussion_heading")
        .unwrap()
        .1 = "Reader notes";
    let saved = submit(&app, url, &auth, &form).await;
    assert_eq!(saved.status(), StatusCode::SEE_OTHER);
    assert_eq!(saved.headers()[header::LOCATION], "/admin?notice=saved");
    let editor = props(get(&app, "/editor", &auth, MEDIA).await).await;
    assert_eq!(editor["defaultAuthor"], "Private byline");
    drop(app);

    let app = start();
    for path in ["/", "/blog", FEATURE, "/editor", "/admin"] {
        let html = bytes(get(&app, path, &viewer, "text/html").await).await;
        let html = std::str::from_utf8(&html).unwrap();
        assert!(html.contains("data-accent=\"green\""));
        assert!(html.contains("<p>From the trail</p>"));
        assert!(!html.contains("Margin Notes") && !html.contains("Private byline"));
        if matches!(path, "/" | "/blog") {
            assert!(html.contains("name=\"description\" content=\"Trails &amp; tales\""));
        }
        if path == "/" {
            assert!(html.contains("Field Journal — Outside</title>"));
            assert!(html.contains("&lt;script&gt;hello&lt;/script&gt;"));
            assert!(!html.contains("<script>hello</script>"));
        } else if path == FEATURE {
            assert!(html.contains("class=\"eyebrow\">Campfire</p>"));
            assert!(html.contains("id=\"discussion-heading\">Reader notes</h2>"));
            assert!(html.contains("Comments are closed.") && html.contains("Sam Rivera"));
            assert!(!html.contains("class=\"vote-control\"") && !html.contains("Leave a comment"));
        } else if path == "/admin" {
            assert!(!html.contains("action=\"/api/admin/settings\""));
        }
    }
    let archive = props(get(&app, "/blog?sort=top", &viewer, MEDIA).await).await;
    assert_eq!(archive["archive"]["pages"], 4);
    assert_eq!(archive["archive"]["sort"], "latest");
    let vote = format!("/api{FEATURE}/vote");
    assert_eq!(
        submit(&app, &vote, &viewer, &[("csrf", csrf), ("value", "1")])
            .await
            .status(),
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        submit(
            &app,
            &vote,
            &viewer,
            &[("csrf", csrf), ("value", "1"), ("comment", "1")]
        )
        .await
        .status(),
        StatusCode::FORBIDDEN
    );
    let comment = format!("/api{FEATURE}/comments");
    assert_eq!(
        submit(
            &app,
            &comment,
            &viewer,
            &[("csrf", csrf), ("author", "A"), ("body", "Hi")]
        )
        .await
        .status(),
        StatusCode::FORBIDDEN
    );
}
