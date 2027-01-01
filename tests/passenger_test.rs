use aeromind::{AppState, build_app};
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

async fn setup() -> (axum::Router, PgPool) {
    dotenvy::dotenv().ok();

    let database_url =
        std::env::var("DATABASE_URL").expect("DATABASE_URL must be set for passenger tests");

    let pool = PgPool::connect(&database_url)
        .await
        .expect("database connection failed");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("migrations failed");

    (build_app(AppState { db: pool.clone() }), pool)
}

async fn send(app: axum::Router, request: Request<Body>) -> (StatusCode, Value) {
    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);

    (status, body)
}

fn post_json(uri: &str, payload: Value) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(payload.to_string()))
        .unwrap()
}

fn get(uri: &str) -> Request<Body> {
    Request::builder()
        .method("GET")
        .uri(uri)
        .body(Body::empty())
        .unwrap()
}

#[tokio::test]
async fn create_passenger_returns_201() {
    let (app, pool) = setup().await;
    let email = format!("test-{}@example.com", Uuid::new_v4());

    let (status, body) = send(
        app,
        post_json(
            "/passengers",
            json!({
                "full_name": "Test Passenger",
                "email": email,
                "phone": "9876543210"
            }),
        ),
    )
    .await;

    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["data"]["email"], email);

    let id = body["data"]["id"].as_str().unwrap().to_string();
    sqlx::query("DELETE FROM passengers WHERE id = $1")
        .bind(Uuid::parse_str(&id).unwrap())
        .execute(&pool)
        .await
        .unwrap();
}

#[tokio::test]
async fn invalid_passenger_input_returns_400() {
    let (app, _pool) = setup().await;

    let (status, _) = send(
        app,
        post_json(
            "/passengers",
            json!({
                "full_name": "",
                "email": "not-an-email",
                "phone": null
            }),
        ),
    )
    .await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn missing_passenger_returns_404() {
    let (app, _pool) = setup().await;

    let (status, _) = send(app, get(&format!("/passengers/{}", Uuid::new_v4()))).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn duplicate_email_returns_409() {
    let (app, pool) = setup().await;
    let email = format!("dup-{}@example.com", Uuid::new_v4());

    let payload = json!({
        "full_name": "Duplicate Passenger",
        "email": email,
        "phone": null
    });

    let (first, _) = send(app.clone(), post_json("/passengers", payload.clone())).await;
    assert_eq!(first, StatusCode::CREATED);

    let (second, body) = send(app, post_json("/passengers", payload)).await;
    assert_eq!(second, StatusCode::CONFLICT);
    assert!(body["error"].is_string());

    sqlx::query("DELETE FROM passengers WHERE email = $1")
        .bind(&email)
        .execute(&pool)
        .await
        .unwrap();
}

#[tokio::test]
async fn get_existing_passenger_returns_200() {
    let (app, pool) = setup().await;
    let email = format!("find-{}@example.com", Uuid::new_v4());

    let (status, created) = send(
        app.clone(),
        post_json(
            "/passengers",
            json!({
                "full_name": "Find Me",
                "email": email,
                "phone": null
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let id = created["data"]["id"].as_str().unwrap().to_string();

    let (status, body) = send(app, get(&format!("/passengers/{id}"))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["email"], email);

    sqlx::query("DELETE FROM passengers WHERE id = $1")
        .bind(Uuid::parse_str(&id).unwrap())
        .execute(&pool)
        .await
        .unwrap();
}
