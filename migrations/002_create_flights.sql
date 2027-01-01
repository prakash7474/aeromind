CREATE TABLE flights (
    id UUID PRIMARY KEY,
    flight_number VARCHAR(20) UNIQUE NOT NULL,
    airline VARCHAR(100) NOT NULL,
    departure_airport VARCHAR(10) NOT NULL,
    arrival_airport VARCHAR(10) NOT NULL,
    departure_time TIMESTAMPTZ NOT NULL,
    arrival_time TIMESTAMPTZ NOT NULL,
    price NUMERIC(10, 2) NOT NULL,
    available_seats INTEGER NOT NULL DEFAULT 0,
    status VARCHAR(20) NOT NULL DEFAULT 'scheduled',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT valid_airports
        CHECK (departure_airport <> arrival_airport),
    CONSTRAINT valid_price
        CHECK (price >= 0),
    CONSTRAINT valid_seats
        CHECK (available_seats >= 0),
    CONSTRAINT valid_flight_status
        CHECK (status IN ('scheduled', 'delayed', 'cancelled', 'completed')),
    CONSTRAINT valid_flight_times
        CHECK (arrival_time > departure_time)
);

CREATE INDEX idx_flights_route
ON flights (departure_airport, arrival_airport);

CREATE INDEX idx_flights_departure_time
ON flights (departure_time);

CREATE INDEX idx_flights_status
ON flights (status);
