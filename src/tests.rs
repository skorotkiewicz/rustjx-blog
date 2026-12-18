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
    assert!(
        std::str::from_utf8(&home)
            .unwrap()
            .contains("The quiet work of paying attention")
    );
    assert_eq!(
        get(&app, "/blog/not-a-post", "", "text/html")
            .await
            .status(),
        StatusCode::NOT_FOUND
    );
    let search = props(get(&app, "/blog?topic=Technology&q=personal", "", MEDIA).await).await;
    assert_eq!(search["archive"]["count"], 1);
    assert_eq!(search["archive"]["notes"][0]["slug"], "a-smaller-internet");

    let detail = get(&app, FEATURE, "", MEDIA).await;
    assert_eq!(detail.headers()[header::CACHE_CONTROL], "private, no-store");
    let viewer = cookie(&detail);
    let detail = props(detail).await;
    let csrf = detail["csrf"].as_str().unwrap();
    assert_eq!(detail["discussion"]["article"]["score"], 0);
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
    assert!(!html.contains("<script>alert(1)</script>"));
    assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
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

    let form = [
        ("title", "Test post!"),
        ("excerpt", "A test summary."),
        ("body", "First paragraph."),
        ("author", "The editor"),
        ("topic", "Craft"),
        ("art", "5"),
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
    let publish = submit(&app, "/api/editor/publish", &auth, &form).await;
    assert_eq!(publish.status(), StatusCode::SEE_OTHER);
    assert_eq!(
        publish.headers()[header::LOCATION],
        "/blog/test-post?notice=published"
    );
    let duplicate = submit(&app, "/api/editor/publish", &auth, &form).await;
    assert_eq!(
        duplicate.headers()[header::LOCATION],
        "/blog/test-post-2?notice=published"
    );
    let mut edit = form;
    edit[0].1 = "Edited post";
    let saved = submit(&app, "/api/editor/posts/test-post/edit", &auth, &edit).await;
    assert_eq!(
        saved.headers()[header::LOCATION],
        "/blog/test-post?notice=saved"
    );
    let article = props(get(&app, "/blog/test-post", &auth, MEDIA).await).await;
    assert_eq!(article["discussion"]["article"]["title"], "Edited post");
    assert_eq!(article["canEdit"], true);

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
    let remaining = crate::posts::archive(&db, Default::default(), false).unwrap();
    assert_eq!(remaining.count, 8);
    let discussion = crate::posts::discussion(
        &db,
        FEATURE.trim_start_matches("/blog/"),
        viewer.split_once('=').unwrap().1,
        None,
    )
    .unwrap()
    .unwrap();
    assert_eq!(discussion.article.vote, 1);
    assert_eq!(discussion.comments.len(), 1);
    assert_eq!(
        db.query_row("SELECT count(*) FROM comment_votes", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        0
    );
}
