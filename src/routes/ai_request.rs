use crate::config::AI_REQUEST_ROUTE;
use axum::{Router, routing::post};

async fn ai_request() {
    // cals for ai request service
    // returns data to frontend
}

pub fn router() -> Router {
    Router::new().route(AI_REQUEST_ROUTE, post(ai_request))
}
