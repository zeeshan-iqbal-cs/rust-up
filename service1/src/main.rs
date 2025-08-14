use axum::{routing::get, Router};
use dotenv::dotenv;
use sqlx::postgres::PgPoolOptions;
use std::env;
use std::net::SocketAddr;

pub async fn create_app() -> Router {
    dotenv().ok();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to create pool.");

    let aws_config = aws_config::load_from_env().await;
    let dynamodb_client = aws_sdk_dynamodb::Client::new(&aws_config);

    Router::new()
        .route("/", get(handler))
        .route("/dynamodb", get(dynamodb_handler))
        .route("/postgres", get(postgres_handler))
        .with_state(pool)
        .with_state(dynamodb_client)
}

#[tokio::main]
async fn main() {
    let app = create_app().await;

    let addr = SocketAddr::from(([127, 0, 0, 1], 3001));
    println!("Service 1 listening on {}", addr);
    axum::Server::bind(&addr)
        .serve(app.into_make_service())
        .await
        .unwrap();
}

async fn handler() -> &'static str {
    "Hello, World from Service 1!"
}

async fn dynamodb_handler(
    axum::extract::State(client): axum::extract::State<aws_sdk_dynamodb::Client>,
) -> String {
    match client.list_tables().send().await {
        Ok(output) => format!("DynamoDB tables: {:?}", output.table_names),
        Err(e) => format!("Error listing DynamoDB tables: {:?}", e),
    }
}

async fn postgres_handler(
    axum::extract::State(pool): axum::extract::State<sqlx::PgPool>,
) -> String {
    let row: (String,) = sqlx::query_as("SELECT current_database()")
        .fetch_one(&pool)
        .await
        .unwrap();
    format!("PostgreSQL current database: {}", row.0)
}