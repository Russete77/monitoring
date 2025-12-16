//! VMS API Service
//! Gateway REST/GraphQL

use anyhow::Result;
use axum::{
    routing::{delete, get, post},
    Router,
};
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::RwLock;
use tracing::info;
use tracing_subscriber;

mod routes;

use routes::cameras::*;
use routes::streams::*;
use routes::recordings::*;
use routes::onvif::*;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_target(false)
        .with_level(true)
        .init();

    info!("🚀 VMS API Service starting...");
    info!("Version: {}", env!("CARGO_PKG_VERSION"));

    // State compartilhado (em produção seria Redis/Postgres)
    let camera_store = Arc::new(RwLock::new(Vec::new()));

    // Rotas da API
    let api_routes = Router::new()
        // Cameras
        .route("/cameras", get(list_cameras).post(create_camera))
        .route("/cameras/:id", get(get_camera).delete(delete_camera))
        // ONVIF Discovery
        .route("/cameras/discover", post(discover_cameras))
        .route("/cameras/profiles", post(get_camera_profiles))
        .route("/cameras/ptz", post(control_ptz))
        // Streams
        .route("/streams", post(start_stream))
        .route("/streams/:id", delete(stop_stream))
        // Recordings
        .route("/recordings/:camera_id", get(list_recordings))
        .route("/recordings/:camera_id/:recording_id", get(download_recording))
        .with_state(camera_store);

    let app = Router::new()
        .route("/health", get(routes::health_check))
        .route("/metrics", get(|| async { "# API metrics\nvms_api_requests_total 0\n" }))
        .nest("/api/v1", api_routes)
        .fallback(routes::not_found);

    let addr = std::net::SocketAddr::from(([0, 0, 0, 0], 9095));
    let listener = TcpListener::bind(addr).await?;

    info!("🌐 HTTP API listening on http://{}", addr);
    info!("📚 API docs: http://{}/api/v1", addr);
    info!("✅ Service initialized successfully");
    info!("Press Ctrl+C to stop");

    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            tokio::signal::ctrl_c().await.ok();
        })
        .await?;

    info!("👋 Goodbye!");
    Ok(())
}
