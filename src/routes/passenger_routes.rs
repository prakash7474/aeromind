use axum::{
    Router,
    routing::{get, post},
};

use crate::{AppState, handlers::passenger_handler};

pub fn passenger_routes() -> Router<AppState> {
    Router::new()
        .route(
            "/passengers",
            post(passenger_handler::create_passenger).get(passenger_handler::get_passengers),
        )
        .route("/passengers/{id}", get(passenger_handler::get_passenger))
}
