pub(super) async fn load(page: Page, Path(slug): Path<String>) -> Response {
    let Some(post) = posts::find(&slug) else {
        return page.not_found().await;
    };
    page.render(json!({ "post": post }), Metadata::title(post.title)).await
}
