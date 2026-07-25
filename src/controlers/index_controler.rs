use crate::config::WEB_PAGE_TITLE;
use crate::views::index_view::IndexTemplate;
use askama::Template;
use axum::response::Html;

pub async fn index_page() -> Html<String> {
    let template = IndexTemplate {
        title: WEB_PAGE_TITLE.to_string(),
    };
    Html(template.render().unwrap())
}
