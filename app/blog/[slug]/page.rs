use crate::blog::{self, Blog, DiscussionQuery, Error};
use axum::{
    Extension,
    extract::{Path, Query},
    http::HeaderMap,
    response::Response,
};
use rustjx::Page;

pub(super) async fn load(
    page: Page,
    Extension(blog): Extension<Blog>,
    Path(slug): Path<String>,
    Query(query): Query<DiscussionQuery>,
    headers: HeaderMap,
) -> Result<Response, Error> {
    blog::article(page, blog, slug, query, headers).await
}
