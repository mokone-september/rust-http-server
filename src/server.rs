use crate::router;
use axum::Router;
use std::net::SocketAddr;
use tokio::signal;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tower::ServiceBuilder;

pub async fn run(addr: &str) -> Result<(), Box<dyn std::error::Error>> {
    // Parse address
    let addr: SocketAddr = addr.parse()?;

    // Build router with routes only (no middleware here)
    let app = Router::new()
        .merge(router::routes())
        // .layer(TraceLayer::new_for_http())
        // .layer(
        //     CorsLayer::new()
        //         .allow_origin(Any)
        //         .allow_methods(Any)
        //         .allow_headers(Any),
        // )
        .into_make_service();

    tracing::info!("Server running on http://{}", addr);
    tracing::info!("Press Ctrl+C to stop\n");

    // Run server with graceful shutdown
    let listener = std::net::TcpListener::bind(&addr)?;
    
    axum::Server::from_tcp(listener)?
        .serve(app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {
            tracing::info!("\nShutting down gracefully...");
        },
        _ = terminate => {
            tracing::info!("Received terminate signal, shutting down...");
        },
    }
}