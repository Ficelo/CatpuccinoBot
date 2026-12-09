use dotenvy::dotenv;
use sqlx::postgres::PgPoolOptions;
use axum::{Extension, Router};
use utoipa::{OpenApi};
use utoipa_swagger_ui::SwaggerUi;
use tracing::{info, Level};
use tracing_subscriber;

mod persons;

#[derive(OpenApi)]
#[openapi(
    paths(
        persons::get_persons,
        persons::get_person,
        persons::post_person,
        persons::put_person,
        persons::delete_person
    ),
    components(
        schemas(persons::Person)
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
        .layer(Extension(pool))
        .merge(SwaggerUi::new("/swagger-ui").url("/api-doc/openapi.json", ApiDoc::openapi()));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:5000").await.unwrap();
    info!("Server is running on http://0.0.0.0:5000");
    axum::serve(listener, app).await.unwrap();

    Ok(())
}
