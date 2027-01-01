
# AeroMind

AI-powered flight recovery and passenger assistance system.

AeroMind helps passengers recover from flight disruptions by identifying cancelled flights, finding alternative flights, evaluating options and assisting with rebooking.

## Current Development Status

### Phase 1 – Backend Foundation
- Rust backend using Axum.
- PostgreSQL database using SQLx.
- Passenger CRUD operations.
- Structured API error handling.
- Request execution timing logs.
- Initial flight-ranking computation module.

## Technology Stack

- Rust
- Axum
- Tokio
- PostgreSQL
- SQLx
- Serde
- Tracing

## Project Structure

```text
aeromind/
├── migrations/
├── src/
│   ├── compute/
│   ├── db/
│   ├── handlers/
│   ├── models/
│   ├── repositories/
│   ├── routes/
│   ├── config.rs
│   ├── error.rs
│   └── main.rs
├── tests/
├── .env.example
├── .gitignore
├── Cargo.toml
└── README.md
```

## Database Configuration

Create a `.env` file:

```env
DATABASE_URL=postgres://aeromind:aeromind_dev@localhost:5432/aeromind
HOST=127.0.0.1
PORT=3000
RUST_LOG=info
```

Never commit your `.env` file.

## Run the Application

```bash
cargo check
cargo run
```

## Run Tests

```bash
cargo test
```

## Health Endpoint

```http
GET /health
```

## Development Roadmap

- Phase 1: Backend foundation.
- Phase 2: Flight management system.
- Phase 3: Flight recovery and alternatives.
- Phase 4: Blood computation experiments.
- Phase 5: AI passenger assistance.
- Phase 6: Rebooking workflow and integration.
