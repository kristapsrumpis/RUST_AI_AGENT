use axum::{Router, routing::get};

async fn hello() -> &'static str {
    "hello, from rust! from rout"
}

pub fn router() -> Router {
    Router::new().route("/", get(hello))
}
