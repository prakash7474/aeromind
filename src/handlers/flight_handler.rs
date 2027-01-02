use std::time::Instant;

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use rust_decimal::Decimal;
use serde_json::json;
use uuid::Uuid;

use crate::{
    AppState, error::AppError, models::flight_request::CreateFlightRequest,
    repositories::flight_repository,
};

const ALLOWED_STATUSES: [&str; 4] = ["scheduled", "delayed", "cancelled", "completed"];

fn validate_flight_request(data: &CreateFlightRequest) -> Result<(), AppError> {
    if data.flight_number.trim().is_empty()
        || data.airline.trim().is_empty()
        || data.departure_airport.trim().is_empty()
        || data.arrival_airport.trim().is_empty()
    {
        return Err(AppError::BadRequest(
            "Flight number, airline and airports are required".to_string(),
        ));
    }

    if data
        .departure_airport
        .eq_ignore_ascii_case(&data.arrival_airport)
    {
        return Err(AppError::BadRequest(
            "Departure airport and arrival airport must be different".to_string(),
        ));
    }

    if data.arrival_time <= data.departure_time {
        return Err(AppError::BadRequest(
            "Arrival time must be later than departure time".to_string(),
        ));
    }

    if data.price < Decimal::ZERO {
        return Err(AppError::BadRequest(
            "Price must be zero or greater".to_string(),
        ));
    }

    if data.available_seats < 0 {
        return Err(AppError::BadRequest(
            "Available seats must be zero or greater".to_string(),
        ));
    }

    if !ALLOWED_STATUSES.contains(&data.status.as_str()) {
        return Err(AppError::BadRequest(format!(
            "Status must be one of: {}",
            ALLOWED_STATUSES.join(", ")
        )));
    }

    Ok(())
}

fn map_flight_db_error(error: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(db_error) = &error {
        if db_error.code().as_deref() == Some("23505") {
            return AppError::Conflict("Flight with this flight number already exists".to_string());
        }
    }

    AppError::from(error)
}

pub async fn create_flight(
    State(state): State<AppState>,
    Json(data): Json<CreateFlightRequest>,
) -> Result<(StatusCode, Json<serde_json::Value>), AppError> {
    validate_flight_request(&data)?;

    let start = Instant::now();
    let flight = flight_repository::create_flight(&state.db, &data)
        .await
        .map_err(map_flight_db_error)?;
    tracing::info!(
        elapsed_us = start.elapsed().as_micros(),
        "Create flight query completed"
    );

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "message": "Flight created successfully",
            "data": flight
        })),
    ))
}

pub async fn get_flights(
    State(state): State<AppState>,
) -> Result<Json<serde_json::Value>, AppError> {
    let start = Instant::now();
    let flights = flight_repository::get_all_flights(&state.db)
        .await
        .map_err(map_flight_db_error)?;
    tracing::info!(
        elapsed_us = start.elapsed().as_micros(),
        count = flights.len(),
        "Get flights query completed"
    );

    Ok(Json(json!({
        "data": flights
    })))
}

pub async fn get_flight(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let start = Instant::now();
    let flight = flight_repository::get_flight_by_id(&state.db, id)
        .await
        .map_err(map_flight_db_error)?;
    tracing::info!(
        elapsed_us = start.elapsed().as_micros(),
        "Get flight query completed"
    );

    match flight {
        Some(data) => Ok(Json(json!({
            "data": data
        }))),

        None => Err(AppError::NotFound("Flight not found".to_string())),
    }
}
