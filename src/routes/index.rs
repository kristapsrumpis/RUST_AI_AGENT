use crate::controlers::index_controler::get_home_message;
use crate::views::index_view::IndexTemplate;
use askama::Template;
use axum::{Router, response::Html, routing::get};

async fn hello() -> Html<String> {
    let message: &str = get_home_message().await;

    let template = IndexTemplate {
        title: "Rust Webserver".to_string(),
        message: message.to_string(),
    };
    Html(template.render().unwrap())
}

pub fn router() -> Router {
    Router::new().route("/", get(hello))
}
