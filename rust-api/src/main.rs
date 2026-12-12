use dotenvy::dotenv;
use sqlx::postgres::PgPoolOptions;
use axum::{Extension, Router};
use utoipa::{OpenApi};
use utoipa_swagger_ui::SwaggerUi;
use tracing::{info, Level};
use tracing_subscriber;

mod persons;
mod messages;
mod agents;
mod procs;

#[derive(OpenApi)]
#[openapi(
    paths(
        persons::get_persons,
        persons::get_person,
        persons::post_person,
        persons::put_person,
        persons::delete_person,
        messages::get_messages,
        messages::get_message,
        messages::post_message,
        messages::put_message,
        messages::delete_message,
        agents::get_agents,
        agents::get_agent,
        agents::post_agent,
        agents::put_agent,
        agents::delete_agent,
        procs::get_procs,
        procs::get_proc,
        procs::post_proc,
        procs::put_proc,
        procs::delete_proc
    ),
    components(
        schemas(persons::Person),
        schemas(messages::Message),
        schemas(agents::Agent),
        schemas(procs::Proc)
    )
)]
struct ApiDoc;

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

    sqlx::migrate!().run(&pool).await?;

    let app = Router::new()
        .merge(persons::router())
        .merge(messages::router())
        .merge(agents::router())
        .merge(procs::router())
        .layer(Extension(pool))
        .merge(SwaggerUi::new("/swagger-ui").url("/api-doc/openapi.json", ApiDoc::openapi()));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:5000").await.unwrap();
    info!("Server is running on http://0.0.0.0:5000");
    axum::serve(listener, app).await.unwrap();

    Ok(())
}
