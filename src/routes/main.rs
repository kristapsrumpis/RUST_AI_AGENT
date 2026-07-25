use crate::config::INDEX_ROUTE;
use crate::controlers::index_controler::index_page;
use axum::{Router, routing::get};

pub fn router() -> Router {
    Router::new().route(INDEX_ROUTE, get(index_page))
}
