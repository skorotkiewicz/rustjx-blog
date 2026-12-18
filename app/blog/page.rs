use axum::response::Response;
use rustjx::{Metadata, Page};

pub(super) async fn load(page: Page) -> Response {
    page.render((), Metadata::title("Field notes")).await
}
