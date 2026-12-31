mod compute;
mod config;
mod db;
mod error;
mod handlers;
mod models;
mod repositories;
mod routes;

use axum::{Router, routing::get};
use sqlx::PgPool;
use tower_http::trace::TraceLayer;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    let config = config::Config::load()?;

    let db = db::connect_database(&config.database_url).await?;

    sqlx::migrate!("./migrations").run(&db).await?;

    let state = AppState { db };

    let app = Router::new()
        .route("/health", get(|| async { "AeroMind API is running" }))
        .merge(routes::passenger_routes::passenger_routes())
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let address = format!("{}:{}", config.host, config.port);

    let listener = tokio::net::TcpListener::bind(&address).await?;

    tracing::info!("AeroMind server running at {}", address);

    axum::serve(listener, app).await?;

    Ok(())
}
