use crate::blog::{self, Blog, AdminQuery, Error};
use axum::{Extension, extract::Query, http::HeaderMap, response::Response};
use rustjx::Page;

pub(super) async fn load(
    page: Page,
    Extension(blog): Extension<Blog>,
    Query(query): Query<AdminQuery>,
    headers: HeaderMap,
) -> Result<Response, Error> {
    blog::admin(page, blog, query, headers).await
}
