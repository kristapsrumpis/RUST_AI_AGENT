use axum::Router;
use rust_webserver::config::{ADDRESS, PORT, SERVER_RUN_ADRES};
use rust_webserver::routes::index;
use std::net::SocketAddr;
use tower_http::services::ServeDir;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .merge(index::router())
        .nest_service("/static", ServeDir::new("src/static"));

    let addr = SocketAddr::from((ADDRESS, PORT));

    println!("Server running at {SERVER_RUN_ADRES}{PORT}");

    axum::serve(tokio::net::TcpListener::bind(addr).await.unwrap(), app)
        .await
        .unwrap();
}
