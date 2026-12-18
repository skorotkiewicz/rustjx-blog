use crate::{
    blog::{self, Blog, Error},
    posts::ArchiveQuery,
};
use axum::{Extension, extract::Query, http::HeaderMap, response::Response};
use rustjx::Page;

pub(super) async fn load(
    page: Page,
    Extension(blog): Extension<Blog>,
    Query(query): Query<ArchiveQuery>,
    headers: HeaderMap,
) -> Result<Response, Error> {
    blog::archive(page, blog, query, false, headers).await
}
