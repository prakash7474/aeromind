use sqlx::PgPool;
use uuid::Uuid;

use crate::models::passenger::{CreatePassenger, Passenger};

pub async fn create_passenger(
    pool: &PgPool,
    data: CreatePassenger,
) -> Result<Passenger, sqlx::Error> {
    let id = Uuid::new_v4();

    sqlx::query_as::<_, Passenger>(
        r#"
        INSERT INTO passengers
            (id, full_name, email, phone)
        VALUES ($1, $2, $3, $4)
        RETURNING id, full_name, email, phone, created_at
        "#,
    )
    .bind(id)
    .bind(data.full_name)
    .bind(data.email)
    .bind(data.phone)
    .fetch_one(pool)
    .await
}

pub async fn get_all_passengers(pool: &PgPool) -> Result<Vec<Passenger>, sqlx::Error> {
    sqlx::query_as::<_, Passenger>(
        r#"
        SELECT id, full_name, email, phone, created_at
        FROM passengers
        ORDER BY created_at DESC
        "#,
    )
    .fetch_all(pool)
    .await
}

pub async fn get_passenger_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<Passenger>, sqlx::Error> {
    sqlx::query_as::<_, Passenger>(
        r#"
        SELECT id, full_name, email, phone, created_at
        FROM passengers
        WHERE id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await
}
