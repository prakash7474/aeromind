use aeromind::{AppState, build_app};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    let config = aeromind::config::Config::load()?;

    let db = aeromind::db::connect_database(&config.database_url).await?;

    sqlx::migrate!("./migrations").run(&db).await?;

    let state = AppState { db };

    let app = build_app(state);

    let address = format!("{}:{}", config.host, config.port);

    let listener = tokio::net::TcpListener::bind(&address).await?;

    tracing::info!("AeroMind server running at {}", address);

    axum::serve(listener, app).await?;

    Ok(())
}
