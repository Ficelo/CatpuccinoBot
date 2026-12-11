use axum::{Extension, Json, Router, extract::Path, http::StatusCode, routing::get};
use sqlx::{Pool, Postgres};
use tracing::info;
use utoipa::{ToSchema};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, ToSchema)]
pub struct Message {
    id: Option<i32>,
    discord_name: Option<String>,
    text: Option<String>,
    attachment_link: Option<String>,
    messages_date: Option<String>
}

pub fn router() -> Router {
    Router::new()
        .route("/messages", get(get_messages).post(post_message))
        .route("/messages/{id}", get(get_message).put(put_message).delete(delete_message))
}

#[utoipa::path(
    get,
    path="/messages",
    responses(
        (status = 200, body=[Message]),
        (status = 500)
    )
)]
pub async fn get_messages(Extension(pool): Extension<Pool<Postgres>>) -> Result<Json<Vec<Message>>, StatusCode> {
    info!("Get messages request received");
    let messages = sqlx::query_as!(Message, "SELECT * FROM messages")
        .fetch_all(&pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(messages))
}

#[utoipa::path(
    get,
    path = "/messages/{id}",
    responses(
        (status = 200, body=Message),
        (status = 404)
    )
)]
pub async fn get_message(Extension(pool): Extension<Pool<Postgres>>, Path(id): Path<i32>) -> Result<Json<Message>, StatusCode> {
    info!("Get message request received");
    let message = sqlx::query_as!(Message, "SELECT * FROM messages WHERE id = $1", id)
        .fetch_one(&pool)
        .await
        .map_err(|_| StatusCode::NOT_FOUND)?;

    Ok(Json(message))
}

#[utoipa::path(
    post,
    path= "/messages",
    request_body(
        description = "Basic message",
        content(
            (Message)
        )
    ),
    responses(
        (status = 200, body=Message),
        (status = 404)
    )
)]
pub async fn post_message(Extension(pool): Extension<Pool<Postgres>>, Json(new_message): Json<Message>) -> Result<Json<Message>, StatusCode> {
    info!("Post message request received");
    let message = sqlx::query_as!(
        Message,
        "INSERT INTO messages (discord_name, text, attachment_link, messages_date) VALUES ($1, $2, $3, $4) RETURNING *;",
        new_message.discord_name,
        new_message.text,
        new_message.attachment_link,
        new_message.messages_date
    )
    .fetch_one(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(message))
}

#[utoipa::path(
    put,
    path = "/messages/{id}",
    request_body(
        description = "Basic message",
        content(
            (Message)
        )
    ),
    responses(
        (status = 200, body=Message),
        (status = 404),
        (status = 500)
    )
)]
pub async fn put_message(Extension(pool): Extension<Pool<Postgres>>, Json(updated_message): Json<Message>) -> Result<Json<Message>, StatusCode> {
    info!("Put message request received");
    let message = sqlx::query_as!(
        Message,
        "UPDATE messages SET discord_name = $1, text = $2, attachment_link = $3,  messages_date = $4 WHERE id = $5 RETURNING *",
        updated_message.discord_name,
        updated_message.text,
        updated_message.attachment_link,
        updated_message.messages_date,
        updated_message.id
    )
    .fetch_one(&pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(message))
}

#[utoipa::path(
    delete,
    path = "/messages/{id}",
    responses(
        (status = 200, body=[String]),
        (status = 404)
    )
)]
async fn delete_message(Extension(pool): Extension<Pool<Postgres>>, Path(id): Path<i32>) -> Result<Json<String>, StatusCode> {
    info!("Delete message request received");
    let rows_affected = sqlx::query!(
        "DELETE FROM messages WHERE id = $1", id
    )
    .execute(&pool)
    .await
    .unwrap()
    .rows_affected();
    
    if rows_affected == 0 {
        Err(StatusCode::NOT_FOUND)
    } else {
        Ok(Json("Message deleted".to_string()))
    }
}
