use axum::{Extension, Json, Router, http::StatusCode, routing::get};
use sqlx::{Pool, Postgres};
use tracing::info;
use utoipa::ToSchema;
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
        .route("/messages", get(get_messages).post(post_messages))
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
pub async fn post_messages(Extension(pool): Extension<Pool<Postgres>>, Json(new_message): Json<Message>) -> Result<Json<Message>, StatusCode> {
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
