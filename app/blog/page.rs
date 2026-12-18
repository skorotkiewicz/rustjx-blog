use crate::{
    blog::{self, Blog, Error},
    posts::ArchiveQuery,
};
use axum::{Extension, extract::Query, response::Response};
use rustjx::Page;

pub(super) async fn load(
    page: Page,
    Extension(blog): Extension<Blog>,
    Query(query): Query<ArchiveQuery>,
) -> Result<Response, Error> {
    blog::archive(page, blog, query, false).await
}
