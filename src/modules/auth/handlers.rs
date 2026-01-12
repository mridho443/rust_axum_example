use crate::dtos::auth::{AuthResponse, LoginRequest, RegisterRequest};
use crate::error::AppError;
use crate::modules::auth::service::AuthService;
use crate::state::AppState;
use axum::{Json, Router, extract::State, routing::post};
use validator::Validate;

#[utoipa::path(
    post,
    path = "/auth/register",
    request_body = RegisterRequest,
    responses(
        (status = 200, description = "User registered successfully", body = AuthResponse),
        (status = 400, description = "Validation error or Bad Request"),
        (status = 500, description = "Internal Server Error")
    ),
    tag = "auth"
)]
#[tracing::instrument(skip(state))]
pub async fn register(
    State(state): State<AppState>,
    Json(req): Json<RegisterRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    req.validate()?;
    let service = AuthService::new(state);
    let res = service.register(req).await?;
    Ok(Json(res))
}

#[utoipa::path(
    post,
    path = "/auth/login",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "User logged in successfully", body = AuthResponse),
        (status = 400, description = "Validation error or Bad Request"),
        (status = 401, description = "Unauthorized"),
        (status = 500, description = "Internal Server Error")
    ),
    tag = "auth"
)]
#[tracing::instrument(skip(state))]
pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    req.validate()?;
    let service = AuthService::new(state);
    let res = service.login(req).await?;
    Ok(Json(res))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/auth/register", post(register))
        .route("/auth/login", post(login))
}
