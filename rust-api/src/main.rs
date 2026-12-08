use dotenvy::dotenv;
use sqlx::{
    postgres::PgPoolOptions,
    Pool,
    Postgres
};
use axum::{
    Extension, Router, extract::Path, http::StatusCode, routing::get, Json
};
use serde::{
    Serialize,
    Deserialize
};
use tracing::{info, Level};
use tracing_subscriber;


#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {

    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .init();

    dotenv().ok();
    let url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set");
    let pool = PgPoolOptions::new().connect(&url).await?;
    info!("Connected to the database");

    let app = Router::new()
        .route("/persons", get(get_persons).post(post_person))
        .route("/persons/{id}", get(get_person))
        .layer(Extension(pool));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:5000").await.unwrap();
    info!("Server is running on http://0.0.0.0:5000");
    axum::serve(listener, app).await.unwrap();

    Ok(())
}

#[derive(Serialize, Deserialize)]
struct Person {
    id: Option<i32>,
    discord_name: Option<String>,
    ffxiv_name: Option<String>,
    ffxiv_surname: Option<String>,
    ffxiv_server: Option<String>,
}

async fn get_persons(Extension(pool): Extension<Pool<Postgres>>) -> Result<Json<Vec<Person>>, StatusCode> {
    info!("Get person request received");
    let persons = sqlx::query_as!(Person, "SELECT * FROM persons")
        .fetch_all(&pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(persons))
}

async fn get_person(Extension(pool): Extension<Pool<Postgres>>, Path(id): Path<i32>) -> Result<Json<Person>, StatusCode> {
    let person = sqlx::query_as!(Person, "SELECT * FROM persons WHERE id = $1", id)
        .fetch_one(&pool)
        .await
        .map_err(|_| StatusCode::NOT_FOUND)?;

    Ok(Json(person))
}

async fn post_person(Extension(pool): Extension<Pool<Postgres>>, Json(new_person): Json<Person>) -> Result<Json<Person>, StatusCode> {
    info!("Post person request received");
    let person = sqlx::query_as!(
        Person, 
        "INSERT INTO persons (discord_name, ffxiv_name, ffxiv_surname, ffxiv_server) VALUES ($1, $2, $3, $4) RETURNING *",
        new_person.discord_name,
        new_person.ffxiv_name,
        new_person.ffxiv_surname,
        new_person.ffxiv_server
    )
    .fetch_one(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(person))
}
