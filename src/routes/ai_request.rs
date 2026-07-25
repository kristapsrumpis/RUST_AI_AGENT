use crate::config::AI_REQUEST_ROUTE;
use crate::controlers::ai_request_controler::ai_request;
use axum::{Router, routing::post};

// router for ai request routes
pub fn router() -> Router {
    Router::new().route(AI_REQUEST_ROUTE, post(ai_request))
}
