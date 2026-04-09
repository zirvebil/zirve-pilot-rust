use axum::{
    routing::get,
    Json, Router,
};
use serde::Serialize;
use std::time::Instant;
use zirve_sdk::ZirveClient;

#[derive(Serialize)]
struct ServiceStatus {
    service: String,
    status: bool,
    latency_ms: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Init Zirve SDK
    let zirve = ZirveClient::new().await?;
    let zirve = std::sync::Arc::new(zirve);

    let app = Router::new()
        .route("/healthz", get(|| async { "OK" }))
        .route("/api/sdk-status", get({
            let z = zirve.clone();
            move || async move {
                let mut statuses = Vec::new();

                // DB Check
                let db_start = Instant::now();
                let db_health = z.db.health().await;
                statuses.push(ServiceStatus {
                    service: "PostgreSQL".into(),
                    status: db_health,
                    latency_ms: format!("{}ms", db_start.elapsed().as_millis()),
                });

                // Cache Check
                let cache_start = Instant::now();
                let cache_health = z.cache.health().await;
                statuses.push(ServiceStatus {
                    service: "Redis".into(),
                    status: cache_health,
                    latency_ms: format!("{}ms", cache_start.elapsed().as_millis()),
                });

                // Storage Check
                let storage_start = Instant::now();
                let storage_health = z.storage.health().await;
                statuses.push(ServiceStatus {
                    service: "MinIO".into(),
                    status: storage_health,
                    latency_ms: format!("{}ms", storage_start.elapsed().as_millis()),
                });

                Json(statuses)
            }
        }));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    println!("Zirve Pilot Rust listening on 0.0.0.0:8080");
    axum::serve(listener, app).await.unwrap();

    Ok(())
}
