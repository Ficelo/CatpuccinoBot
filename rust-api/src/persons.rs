use axum::{Extension, Json, Router, extract::Path, http::StatusCode, routing::get};
use sqlx::{Pool, Postgres};
use serde::{Deserialize, Serialize};
use tracing::info;
use utoipa::ToSchema;

#[derive(Serialize, Deserialize, ToSchema)]
pub struct Person {
    id: Option<i32>,
    discord_name: Option<String>,
    ffxiv_name: Option<String>,
    ffxiv_surname: Option<String>,
    ffxiv_server: Option<String>,
}

pub fn router() -> Router {
    Router::new()
        .route("/persons", get(get_persons).post(post_person))
        .route("/persons/{id}", get(get_person))
}

#[utoipa::path(
    get,
    path = "/persons",
    responses(
        (status = 200, body=[Person]),
        (status = 500)
    )
)]
pub async fn get_persons(Extension(pool): Extension<Pool<Postgres>>) -> Result<Json<Vec<Person>>, StatusCode> {
    info!("Get person request received");
    let persons = sqlx::query_as!(Person, "SELECT * FROM persons")
        .fetch_all(&pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(persons))
}

#[utoipa::path(
    get,
    path = "/persons/{id}",
    responses(
        (status = 200),
        (status = 404)
    )
)]
async fn get_person(Extension(pool): Extension<Pool<Postgres>>, Path(id): Path<i32>) -> Result<Json<Person>, StatusCode> {
    let person = sqlx::query_as!(Person, "SELECT * FROM persons WHERE id = $1", id)
        .fetch_one(&pool)
        .await
        .map_err(|_| StatusCode::NOT_FOUND)?;

    Ok(Json(person))
}

#[utoipa::path(
    post,
    path = "/persons",
    request_body(
        description = "Basic person",
        content(
            (Person)
        )
    ),
    responses(
        (status = 200, body=[Person]),
        (status = 404)
    )
)]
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
