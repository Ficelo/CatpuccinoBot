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
        .route("/persons/{id}", get(get_person).put(put_person).delete(delete_person))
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

#[utoipa::path(
    put,
    path = "/persons/{id}",
    request_body(
        description = "Basic person",
        content(
            (Person)
        )
    ),
    responses(
        (status = 200, body=[Person]),
        (status = 404),
        (status = 500)
    )
)]
async fn put_person(Extension(pool): Extension<Pool<Postgres>>, Json(updated_person): Json<Person>) -> Result<Json<Person>, StatusCode> {
    info!("Put person request received");
    let person = sqlx::query_as!(
        Person,
        "UPDATE persons SET discord_name = $1, ffxiv_name = $2, ffxiv_surname = $3,  ffxiv_server = $4 WHERE id = $5 RETURNING *",
        updated_person.discord_name,
        updated_person.ffxiv_name,
        updated_person.ffxiv_surname,
        updated_person.ffxiv_server,
        updated_person.id
    )
    .fetch_one(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(person))
}

#[utoipa::path(
    delete,
    path = "/persons/{id}",
    responses(
        (status = 200, body=[String]),
        (status = 404)
    )
)]
async fn delete_person(Extension(pool): Extension<Pool<Postgres>>, Path(id): Path<i32>) -> Result<Json<String>, StatusCode> {
    info!("Delete person request received");
    let rows_affected = sqlx::query!(
        "DELETE FROM persons WHERE id = $1", id
    )
    .execute(&pool)
    .await
    .unwrap()
    .rows_affected();
    
    if rows_affected == 0 {
        Err(StatusCode::NOT_FOUND)
    } else {
        Ok(Json("Person deleted".to_string()))
    }
}
