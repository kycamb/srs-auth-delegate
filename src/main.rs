use axum::{extract::Json, http::StatusCode, response::IntoResponse, routing::post, Router};
use clap::Parser;
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[arg(short, long, default_value_t = 8080)]
    port: u16,
}

#[derive(Debug, Deserialize)]
struct SrsWebhookRequest {
    #[serde(default)]
    ip: String,
    #[serde(default)]
    stream: String,
    #[serde(default)]
    param: String,
}

#[derive(Debug, Serialize)]
struct SrsWebhookResponse {
    code: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    msg: Option<String>,
}

fn is_valid_key(key: &str) -> bool {
    ["secret123", "mykey456", "testkey789"].contains(&key)
}

fn check_auth(req: &SrsWebhookRequest) -> bool {
    // Check key in URL params (?key=xxx) OR stream name as key OR localhost IP
    req.param
        .split('&')
        .find_map(|p| p.strip_prefix("key="))
        .filter(|k| is_valid_key(k))
        .is_some()
        || is_valid_key(&req.stream)
        || req.ip.starts_with("127.0.0.1")
        || req.ip.starts_with("::1")
}

async fn auth_handler(Json(req): Json<SrsWebhookRequest>, msg: &str) -> impl IntoResponse {
    let (code, msg) = if check_auth(&req) {
        (0, "success")
    } else {
        (1, msg)
    };
    (
        StatusCode::OK,
        Json(SrsWebhookResponse {
            code,
            msg: Some(msg.to_string()),
        }),
    )
}

async fn on_connect(req: Json<SrsWebhookRequest>) -> impl IntoResponse {
    auth_handler(req, "Authentication failed").await
}

async fn on_publish(req: Json<SrsWebhookRequest>) -> impl IntoResponse {
    auth_handler(req, "Not authorized to publish").await
}

async fn on_play(req: Json<SrsWebhookRequest>) -> impl IntoResponse {
    auth_handler(req, "Not authorized to play").await
}

async fn always_allow(Json(_): Json<SrsWebhookRequest>) -> impl IntoResponse {
    (
        StatusCode::OK,
        Json(SrsWebhookResponse {
            code: 0,
            msg: Some("success".to_string()),
        }),
    )
}

#[tokio::main]
async fn main() {
    let args = Args::parse();
    let app = Router::new()
        .route("/api/v1/clients", post(on_connect))
        .route("/api/v1/streams", post(on_publish))
        .route("/api/v1/sessions", post(on_play))
        .route("/api/v1/unpublish", post(always_allow))
        .route("/api/v1/stop", post(always_allow))
        .route("/health", axum::routing::get(|| async { "OK" }));

    let listener = tokio::net::TcpListener::bind(SocketAddr::from(([0, 0, 0, 0], args.port)))
        .await
        .unwrap();
    axum::serve(listener, app).await.unwrap();
}
