use axum::{
    Router,
    routing::{get, post},
};

use crate::{AppState, handlers::flight_handler};

pub fn flight_routes() -> Router<AppState> {
    Router::new()
        .route(
            "/flights",
            post(flight_handler::create_flight).get(flight_handler::get_flights),
        )
        .route("/flights/{id}", get(flight_handler::get_flight))
}
