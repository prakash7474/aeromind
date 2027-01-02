use sqlx::PgPool;
use uuid::Uuid;

use crate::models::flight::Flight;
use crate::models::flight_request::CreateFlightRequest;

pub async fn get_all_flights(pool: &PgPool) -> Result<Vec<Flight>, sqlx::Error> {
    let flights = sqlx::query_as::<_, Flight>(
        r#"
        SELECT
            id,
            flight_number,
            airline,
            departure_airport,
            arrival_airport,
            departure_time,
            arrival_time,
            price,
            available_seats,
            status
        FROM flights
        ORDER BY departure_time ASC
        "#,
    )
    .fetch_all(pool)
    .await?;

    Ok(flights)
}

pub async fn get_flight_by_id(
    pool: &PgPool,
    flight_id: Uuid,
) -> Result<Option<Flight>, sqlx::Error> {
    let flight = sqlx::query_as::<_, Flight>(
        r#"
        SELECT
            id,
            flight_number,
            airline,
            departure_airport,
            arrival_airport,
            departure_time,
            arrival_time,
            price,
            available_seats,
            status
        FROM flights
        WHERE id = $1
        "#,
    )
    .bind(flight_id)
    .fetch_optional(pool)
    .await?;

    Ok(flight)
}

pub async fn create_flight(
    pool: &PgPool,
    request: &CreateFlightRequest,
) -> Result<Flight, sqlx::Error> {
    let flight = sqlx::query_as::<_, Flight>(
        r#"
        INSERT INTO flights (
            id,
            flight_number,
            airline,
            departure_airport,
            arrival_airport,
            departure_time,
            arrival_time,
            price,
            available_seats,
            status
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
        RETURNING
            id,
            flight_number,
            airline,
            departure_airport,
            arrival_airport,
            departure_time,
            arrival_time,
            price,
            available_seats,
            status
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(&request.flight_number)
    .bind(&request.airline)
    .bind(&request.departure_airport)
    .bind(&request.arrival_airport)
    .bind(request.departure_time)
    .bind(request.arrival_time)
    .bind(request.price)
    .bind(request.available_seats)
    .bind(&request.status)
    .fetch_one(pool)
    .await?;

    Ok(flight)
}
