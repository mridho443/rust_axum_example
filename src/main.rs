mod config;
mod dtos;
mod error;
mod extractors;
mod modules;
mod state;
mod utils;

use axum::Router;
use config::Config;
use sqlx::postgres::PgPoolOptions;
use state::AppState;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

#[derive(OpenApi)]
#[openapi(
    paths(
        modules::auth::handlers::register,
        modules::auth::handlers::login,
        modules::category::handlers::create_category,
        modules::category::handlers::get_categories,
        modules::category::handlers::get_category,
        modules::category::handlers::update_category,
        modules::category::handlers::delete_category,
        modules::product::handlers::create_product,
        modules::product::handlers::get_products,
        modules::product::handlers::get_product,
        modules::product::handlers::update_product,
        modules::product::handlers::delete_product,
    ),
    components(
        schemas(
            dtos::auth::RegisterRequest,
            dtos::auth::LoginRequest,
            dtos::auth::AuthResponse,
            dtos::auth::UserResponse,
            dtos::category::CreateCategoryRequest,
            dtos::category::UpdateCategoryRequest,
            dtos::category::CategoryResponse,
            dtos::product::CreateProductRequest,
            dtos::product::UpdateProductRequest,
            dtos::product::ProductResponse,
        )
    ),
    tags(
        (name = "auth", description = "Authentication endpoints"),
        (name = "category", description = "Category management endpoints"),
        (name = "product", description = "Product management endpoints")
    )
)]
struct ApiDoc;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::init();

    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(&config.rust_log))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&config.database_url)
        .await
        .expect("Failed to connect to database");

    sqlx::migrate!()
        .run(&pool)
        .await
        .expect("Failed to run migrations");

    let app_state = AppState {
        db: pool,
        config: config.clone(),
    };

    let app = Router::new()
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .merge(modules::auth::router())
        .merge(modules::category::router())
        .merge(modules::product::router())
        .route("/health", axum::routing::get(health_check))
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
        .with_state(app_state);

    let addr = format!("{}:{}", config.server_host, config.server_port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("Server running on {}", addr);
    axum::serve(listener, app).await?;

    Ok(())
}

async fn health_check() -> impl axum::response::IntoResponse {
    axum::Json(serde_json::json!({ "status": "ok" }))
}
