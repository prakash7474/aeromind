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

#[cfg(test)]
mod tests {
    use super::*;

    fn candidate(flight_id: &str, price: f64, duration_minutes: u32) -> FlightCandidate {
        FlightCandidate {
            flight_id: flight_id.to_string(),
            price,
            duration_minutes,
        }
    }

    #[test]
    fn ranks_by_lowest_price_first() {
        let ranked = rank_flights(vec![
            candidate("AI202", 5500.0, 180),
            candidate("6E301", 4800.0, 180),
            candidate("UK801", 3200.0, 75),
        ]);

        let ids: Vec<&str> = ranked.iter().map(|f| f.flight_id.as_str()).collect();
        assert_eq!(ids, vec!["UK801", "6E301", "AI202"]);
    }

    #[test]
    fn ranks_equal_prices_by_shorter_duration() {
        let ranked = rank_flights(vec![
            candidate("LONG", 4800.0, 200),
            candidate("SHORT", 4800.0, 120),
            candidate("CHEAP", 4000.0, 300),
        ]);

        let ids: Vec<&str> = ranked.iter().map(|f| f.flight_id.as_str()).collect();
        assert_eq!(ids, vec!["CHEAP", "SHORT", "LONG"]);
    }

    #[test]
    fn handles_empty_list() {
        let ranked = rank_flights(vec![]);
        assert!(ranked.is_empty());
    }
}
