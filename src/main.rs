mod handlers;
mod middleware;
mod router;
mod server;

use tracing_subscriber;

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_target(false)
        .compact()
        .init();

    // Create and run server
    let addr = "127.0.0.1:3000";
    
    match server::run(addr).await {
        Ok(_) => tracing::info!("Server shut down gracefully"),
        Err(e) => tracing::error!("Server error: {}", e),
    }
}