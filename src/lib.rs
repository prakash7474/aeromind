pub mod compute;
pub mod config;
pub mod db;
pub mod error;
pub mod handlers;
pub mod models;
pub mod repositories;
pub mod routes;

use axum::{Router, routing::get};
use sqlx::PgPool;
use tower_http::trace::TraceLayer;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
}

pub fn build_app(state: AppState) -> Router {
    Router::new()
        .route("/health", get(|| async { "AeroMind API is running" }))
        .merge(routes::passenger_routes::passenger_routes())
        .merge(routes::flight_routes::flight_routes())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
