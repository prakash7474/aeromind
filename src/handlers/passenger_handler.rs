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
        return Err(AppError("Invalid passenger details".to_string()));
    }

    let passenger = passenger_repository::create_passenger(&state.db, data).await?;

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
    let passengers = passenger_repository::get_all_passengers(&state.db).await?;

    Ok(Json(json!({
        "data": passengers
    })))
}

pub async fn get_passenger(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let passenger = passenger_repository::get_passenger_by_id(&state.db, id).await?;

    match passenger {
        Some(data) => Ok(Json(json!({
            "data": data
        }))),

        None => Err(AppError("Passenger not found".to_string())),
    }
}
