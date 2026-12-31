pub struct FlightCandidate {
    pub flight_id: String,
    pub price: f64,
    pub duration_minutes: u32,
}

pub fn rank_flights(mut flights: Vec<FlightCandidate>) -> Vec<FlightCandidate> {
    let start = std::time::Instant::now();

    flights.sort_by(|a, b| {
        a.price
            .total_cmp(&b.price)
            .then(a.duration_minutes.cmp(&b.duration_minutes))
    });

    tracing::info!(
        elapsed_us = start.elapsed().as_micros(),
        count = flights.len(),
        "Flight processing completed"
    );

    flights
}
