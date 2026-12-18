use crate::blog::{self, Blog, EditorQuery, Error};
use axum::{Extension, extract::Query, http::HeaderMap, response::Response};
use rustjx::Page;

pub(super) async fn load(
    page: Page,
    Extension(blog): Extension<Blog>,
    Query(query): Query<EditorQuery>,
    headers: HeaderMap,
) -> Result<Response, Error> {
    blog::editor(page, blog, query, headers).await
}
