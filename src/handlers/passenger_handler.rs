use std::time::Instant;

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde_json::json;
use uuid::Uuid;

use crate::{
    AppState, error::AppError, models::passenger::CreatePassenger,
    repositories::passenger_repository,
};

pub async fn create_passenger(
    State(state): State<AppState>,
    Json(data): Json<CreatePassenger>,
) -> Result<(StatusCode, Json<serde_json::Value>), AppError> {
    if data.full_name.trim().is_empty() || data.email.trim().is_empty() || !data.email.contains('@')
    {
        return Err(AppError::BadRequest(
            "Invalid passenger details".to_string(),
        ));
    }

    let start = Instant::now();
    let passenger = passenger_repository::create_passenger(&state.db, data).await?;
    tracing::info!(
        elapsed_us = start.elapsed().as_micros(),
        "Create passenger query completed"
    );

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "message": "Passenger created successfully",
            "data": passenger
        })),
    ))
}

pub async fn get_passengers(
    State(state): State<AppState>,
) -> Result<Json<serde_json::Value>, AppError> {
    let start = Instant::now();
    let passengers = passenger_repository::get_all_passengers(&state.db).await?;
    tracing::info!(
        elapsed_us = start.elapsed().as_micros(),
        count = passengers.len(),
        "Get passengers query completed"
    );

    Ok(Json(json!({
        "data": passengers
    })))
}

pub async fn get_passenger(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let start = Instant::now();
    let passenger = passenger_repository::get_passenger_by_id(&state.db, id).await?;
    tracing::info!(
        elapsed_us = start.elapsed().as_micros(),
        "Get passenger query completed"
    );

    match passenger {
        Some(data) => Ok(Json(json!({
            "data": data
        }))),

        None => Err(AppError::NotFound("Passenger not found".to_string())),
    }
}
