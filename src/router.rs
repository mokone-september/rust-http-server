use crate::handlers;
use axum::{
    routing::{get, post},
    Router,
};

pub fn routes() -> Router {
    Router::new()
        .route("/", get(handlers::home))
        .route("/health", get(handlers::health))
        .route("/api/hello", get(handlers::api_hello))
        .route("/api/time", get(handlers::api_time))
        .route("/api/echo", post(handlers::api_echo))
        .fallback(handlers::not_found)
}