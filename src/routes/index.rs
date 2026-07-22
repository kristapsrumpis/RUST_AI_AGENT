use crate::config::WEB_PAGE_TITLE;
use crate::views::index_view::IndexTemplate;
use askama::Template;
use axum::{Router, response::Html, routing::get};

async fn index() -> Html<String> {
    let template = IndexTemplate {
        title: WEB_PAGE_TITLE.to_string(),
    };
    Html(template.render().unwrap())
}

pub fn router() -> Router {
    Router::new().route("/", get(index))
}
