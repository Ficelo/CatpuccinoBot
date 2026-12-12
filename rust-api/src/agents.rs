use axum::{Extension, Json, Router, extract::Path, http::StatusCode, routing::get};
use serde::{Deserialize, Serialize};
use sqlx::{Pool, Postgres};
use tracing::info;
use utoipa::ToSchema;

#[derive(Serialize, Deserialize, ToSchema)]
pub struct Agent {
    id: Option<i32>,
    name: Option<String>,
}

pub fn router() -> Router {
    Router::new()
        .route("/agents", get(get_agents).post(post_agent))
        .route("/agents/{id}", get(get_agent).put(put_agent).delete(delete_agent))
}

#[utoipa::path(
    get,
    path = "/agents",
    responses(
        (status = 200, body=[Agent]),
        (status = 500)
    )
)]
pub async fn get_agents(Extension(pool): Extension<Pool<Postgres>>) -> Result<Json<Vec<Agent>>, StatusCode> {
    info!("Get agents request received");
    let agents = sqlx::query_as!(Agent, "SELECT * FROM agents")
        .fetch_all(&pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(agents))
}

#[utoipa::path(
    get,
    path = "/agents/{id}",
    responses(
        (status = 200, body=Agent),
        (status = 404)
    )
)]
pub async fn get_agent(Extension(pool): Extension<Pool<Postgres>>, Path(id): Path<i32>) -> Result<Json<Agent>, StatusCode> {
    let agent = sqlx::query_as!(Agent, "SELECT * FROM agents WHERE id = $1", id)
        .fetch_one(&pool)
        .await
        .map_err(|_| StatusCode::NOT_FOUND)?;

    Ok(Json(agent))
}

#[utoipa::path(
    post,
    path = "/agents",
    request_body(description = "Basic agent", content((Agent))),
    responses(
        (status = 200, body=Agent),
        (status = 500)
    )
)]
pub async fn post_agent(Extension(pool): Extension<Pool<Postgres>>, Json(new_agent): Json<Agent>) -> Result<Json<Agent>, StatusCode> {
    info!("Post agent request received");
    let agent = sqlx::query_as!(
        Agent,
        "INSERT INTO agents (name) VALUES ($1) RETURNING *",
        new_agent.name
    )
    .fetch_one(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(agent))
}

#[utoipa::path(
    put,
    path = "/agents/{id}",
    request_body(description = "Basic agent", content((Agent))),
    responses(
        (status = 200, body=Agent),
        (status = 404),
        (status = 500)
    )
)]
pub async fn put_agent(Extension(pool): Extension<Pool<Postgres>>, Path(id): Path<i32>, Json(updated_agent): Json<Agent>) -> Result<Json<Agent>, StatusCode> {
    info!("Put agent request received");
    let agent = sqlx::query_as!(
        Agent,
        "UPDATE agents SET name = $1 WHERE id = $2 RETURNING *",
        updated_agent.name,
        id
    )
    .fetch_one(&pool)
    .await
    .map_err(|_| StatusCode::NOT_FOUND)?;

    Ok(Json(agent))
}

#[utoipa::path(
    delete,
    path = "/agents/{id}",
    responses(
        (status = 200, body=[String]),
        (status = 404)
    )
)]
pub async fn delete_agent(Extension(pool): Extension<Pool<Postgres>>, Path(id): Path<i32>) -> Result<Json<String>, StatusCode> {
    info!("Delete agent request received");
    let rows_affected = sqlx::query!("DELETE FROM agents WHERE id = $1", id)
        .execute(&pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .rows_affected();

    if rows_affected == 0 {
        Err(StatusCode::NOT_FOUND)
    } else {
        Ok(Json("Agent deleted".to_string()))
    }
}
