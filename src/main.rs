use axum::Router;
use rust_webserver::config::{ADDRESS, PORT, SERVER_RUN_ADRES};
use rust_webserver::routes::index;
use std::net::SocketAddr;

#[tokio::main]
async fn main() {
    let app = Router::new().merge(index::router());

    let addr = SocketAddr::from((ADDRESS, PORT));

    println!("Server running at {SERVER_RUN_ADRES}{PORT}");

    axum::serve(tokio::net::TcpListener::bind(addr).await.unwrap(), app)
        .await
        .unwrap();
}
