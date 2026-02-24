use axum::{
    extract::Json,
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Serialize)]
pub struct ApiResponse<T> {
    success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

impl<T: Serialize> ApiResponse<T> {
    fn success(data: T) -> Self {
        Self {
            success: true,
            message: None,
            data: Some(data),
            error: None,
        }
    }

    fn success_with_message(message: String, data: T) -> Self {
        Self {
            success: true,
            message: Some(message),
            data: Some(data),
            error: None,
        }
    }

    fn error(error: String) -> ApiResponse<()> {
        ApiResponse {
            success: false,
            message: None,
            data: None,
            error: Some(error),
        }
    }
}

// Home page handler
pub async fn home() -> Html<&'static str> {
    Html(r#"<!DOCTYPE html>
<html>
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Mokone Rust HTTP Server</title>
    <style>
        body {
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
            max-width: 900px;
            margin: 50px auto;
            padding: 20px;
            line-height: 1.6;
        }
        h1 { color: #CE422B; }
        h2 { color: #333; margin-top: 30px; }
        ul { line-height: 2; }
        a { color: #CE422B; text-decoration: none; }
        a:hover { text-decoration: underline; }
        code {
            background: #f4f4f4;
            padding: 2px 8px;
            border-radius: 4px;
            font-family: 'Courier New', monospace;
        }
        .method {
            display: inline-block;
            color: white;
            padding: 2px 8px;
            border-radius: 3px;
            font-size: 12px;
            font-weight: bold;
            margin-right: 8px;
        }
        .get { background: #61AFFE; }
        .post { background: #49CC90; }
        .feature {
            background: #f9f9f9;
            padding: 10px 15px;
            border-left: 3px solid #CE422B;
            margin: 10px 0;
        }
    </style>
</head>
<body>
    <h1>🦀 Rust Mokone HTTP Server</h1>
    <p>A high-performance, async HTTP server built with Rust, Axum, and Tokio.</p>
    
    <h2>Available Endpoints:</h2>
    <ul>
        <li>
            <span class="method get">GET</span>
            <code>/</code> - <a href="/">This page</a>
        </li>
        <li>
            <span class="method get">GET</span>
            <code>/health</code> - <a href="/health">Health check</a>
        </li>
        <li>
            <span class="method get">GET</span>
            <code>/api/hello</code> - <a href="/api/hello">JSON greeting</a>
        </li>
        <li>
            <span class="method get">GET</span>
            <code>/api/time</code> - <a href="/api/time">Current server time</a>
        </li>
        <li>
            <span class="method post">POST</span>
            <code>/api/echo</code> - Echo back JSON payload
        </li>
    </ul>

    <h2>Features:</h2>
    <div class="feature">✅ Async/await with Tokio runtime</div>
    <div class="feature">✅ Type-safe routing with Axum</div>
    <div class="feature">✅ Graceful shutdown on SIGINT/SIGTERM</div>
    <div class="feature">✅ Request tracing and logging</div>
    <div class="feature">✅ CORS support</div>
    <div class="feature">✅ Structured JSON responses</div>
    <div class="feature">✅ Zero-cost abstractions</div>

    <h2>Performance:</h2>
    <p>Built with Rust's zero-cost abstractions and async I/O for maximum performance and safety.</p>
</body>
</html>"#)
}

// Health check handler
pub async fn health() -> impl IntoResponse {
    (StatusCode::OK, "OK")
}

// API Hello handler
pub async fn api_hello() -> impl IntoResponse {
    let response = ApiResponse::success(json!({
        "version": "1.0.0",
        "timestamp": Utc::now().timestamp(),
        "language": "Rust",
        "framework": "Axum"
    }));

    Json(json!({
        "success": response.success,
        "message": "Hello Mokone, from Rust",
        "data": response.data
    }))
}

// API Time handler
pub async fn api_time() -> impl IntoResponse {
    let now = Utc::now();
    
    let response = ApiResponse::success(json!({
        "timestamp": now.timestamp(),
        "iso8601": now.to_rfc3339(),
        "formatted": now.format("%Y-%m-%d %H:%M:%S UTC").to_string(),
        "timezone": "UTC"
    }));

    Json(response)
}

// API Echo handler
#[derive(Deserialize)]
pub struct EchoPayload {
    #[serde(flatten)]
    data: serde_json::Value,
}

pub async fn api_echo(Json(payload): Json<EchoPayload>) -> impl IntoResponse {
    let payload_str = serde_json::to_string(&payload.data).unwrap_or_default();
    let length = payload_str.len();

    let response = ApiResponse::success_with_message(
        "Echo successful".to_string(),
        json!({
            "received": payload.data,
            "length": length
        }),
    );

    Json(response)
}

// 404 Not Found handler
pub async fn not_found() -> Response {
    let response = ApiResponse::<()>::error("Not Found".to_string());
    
    (
        StatusCode::NOT_FOUND,
        Json(json!({
            "success": response.success,
            "error": response.error,
            "message": "The requested endpoint does not exist"
        })),
    )
        .into_response()
}