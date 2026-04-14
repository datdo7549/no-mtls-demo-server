use axum::{
    routing::get,
    Json,
    Router,
};
use serde::Serialize;
use std::net::SocketAddr;

#[derive(Serialize)]
struct Message {
    message: String,
    status: String,
}

async fn hello() -> Json<Message> {
    Json(Message {
        message: "Hello from Rust backend".to_string(),
        status: "success".to_string(),
    })
}

#[tokio::main]
async fn main() {

    let app = Router::new()
        .route("/api/data", get(hello));

    let port = std::env::var("PORT")
        .unwrap_or_else(|_| "8080".to_string())
        .parse::<u16>()
        .unwrap();

    let addr = SocketAddr::from(([0,0,0,0], port));

    println!("Server running on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .unwrap();

    axum::serve(listener, app)
        .await
        .unwrap();
}