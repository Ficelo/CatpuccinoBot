use axum::{Extension, Json, Router, extract::Path, http::StatusCode, routing::get};
use serde::{Deserialize, Serialize};
use sqlx::{Pool, Postgres};
use tracing::info;
use utoipa::ToSchema;

#[derive(Serialize, Deserialize, ToSchema)]
pub struct Proc {
    id: Option<i32>,
    person_id: Option<i32>,
    message_id: Option<i32>,
    agent_id: Option<i32>,
}

pub fn router() -> Router {
    Router::new()
        .route("/procs", get(get_procs).post(post_proc))
        .route("/procs/{id}", get(get_proc).put(put_proc).delete(delete_proc))
}

#[utoipa::path(
    get,
    path = "/procs",
    responses(
        (status = 200, body=[Proc]),
        (status = 500)
    )
)]
pub async fn get_procs(Extension(pool): Extension<Pool<Postgres>>) -> Result<Json<Vec<Proc>>, StatusCode> {
    info!("Get procs request received");
    let procs = sqlx::query_as!(Proc, "SELECT * FROM procs")
        .fetch_all(&pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(procs))
}

#[utoipa::path(
    get,
    path = "/procs/{id}",
    responses(
        (status = 200, body=Proc),
        (status = 404)
    )
)]
pub async fn get_proc(Extension(pool): Extension<Pool<Postgres>>, Path(id): Path<i32>) -> Result<Json<Proc>, StatusCode> {
    let proc = sqlx::query_as!(Proc, "SELECT * FROM procs WHERE id = $1", id)
        .fetch_one(&pool)
        .await
        .map_err(|_| StatusCode::NOT_FOUND)?;

    Ok(Json(proc))
}

#[utoipa::path(
    post,
    path = "/procs",
    request_body(description = "Basic proc", content((Proc))),
    responses(
        (status = 200, body=Proc),
        (status = 500)
    )
)]
pub async fn post_proc(Extension(pool): Extension<Pool<Postgres>>, Json(new_proc): Json<Proc>) -> Result<Json<Proc>, StatusCode> {
    info!("Post proc request received");
    let proc = sqlx::query_as!(
        Proc,
        "INSERT INTO procs (person_id, message_id, agent_id) VALUES ($1, $2, $3) RETURNING *",
        new_proc.person_id,
        new_proc.message_id,
        new_proc.agent_id
    )
    .fetch_one(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(proc))
}

#[utoipa::path(
    put,
    path = "/procs/{id}",
    request_body(description = "Basic proc", content((Proc))),
    responses(
        (status = 200, body=Proc),
        (status = 404),
        (status = 500)
    )
)]
pub async fn put_proc(Extension(pool): Extension<Pool<Postgres>>, Path(id): Path<i32>, Json(updated_proc): Json<Proc>) -> Result<Json<Proc>, StatusCode> {
    info!("Put proc request received");
    let proc = sqlx::query_as!(
        Proc,
        "UPDATE procs SET person_id = $1, message_id = $2, agent_id = $3 WHERE id = $4 RETURNING *",
        updated_proc.person_id,
        updated_proc.message_id,
        updated_proc.agent_id,
        id
    )
    .fetch_one(&pool)
    .await
    .map_err(|_| StatusCode::NOT_FOUND)?;

    Ok(Json(proc))
}

#[utoipa::path(
    delete,
    path = "/procs/{id}",
    responses(
        (status = 200, body=[String]),
        (status = 404)
    )
)]
pub async fn delete_proc(Extension(pool): Extension<Pool<Postgres>>, Path(id): Path<i32>) -> Result<Json<String>, StatusCode> {
    info!("Delete proc request received");
    let rows_affected = sqlx::query!("DELETE FROM procs WHERE id = $1", id)
        .execute(&pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .rows_affected();

    if rows_affected == 0 {
        Err(StatusCode::NOT_FOUND)
    } else {
        Ok(Json("Proc deleted".to_string()))
    }
}
