use crate::dtos::category::{CategoryResponse, CreateCategoryRequest, UpdateCategoryRequest};
use crate::error::AppError;
use crate::extractors::AuthUser;
use crate::modules::category::service::CategoryService;
use crate::state::AppState;
use axum::{
    Json, Router,
    extract::{Path, State},
    routing::{get, post},
};
use uuid::Uuid;
use validator::Validate;

#[utoipa::path(
    post,
    path = "/categories",
    request_body = CreateCategoryRequest,
    responses(
        (status = 200, description = "Category created successfully", body = CategoryResponse),
        (status = 400, description = "Validation error or Bad Request"),
        (status = 401, description = "Unauthorized"),
        (status = 500, description = "Internal Server Error")
    ),
    tag = "category"
)]
pub async fn create_category(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Json(req): Json<CreateCategoryRequest>,
) -> Result<Json<CategoryResponse>, AppError> {
    req.validate()?;
    tracing::info!("User {} creating category: {}", auth_user.user_id, req.name);
    let service = CategoryService::new(state);
    let res = service.create_category(req).await?;
    Ok(Json(res))
}

#[utoipa::path(
    get,
    path = "/categories",
    responses(
        (status = 200, description = "List of all categories", body = Vec<CategoryResponse>),
        (status = 500, description = "Internal Server Error")
    ),
    tag = "category"
)]
pub async fn get_categories(
    State(state): State<AppState>,
) -> Result<Json<Vec<CategoryResponse>>, AppError> {
    let service = CategoryService::new(state);
    let res = service.get_all_categories().await?;
    Ok(Json(res))
}

#[utoipa::path(
    get,
    path = "/categories/{id}",
    params(
        ("id" = Uuid, Path, description = "Category ID")
    ),
    responses(
        (status = 200, description = "Category details", body = CategoryResponse),
        (status = 404, description = "Category not found"),
        (status = 500, description = "Internal Server Error")
    ),
    tag = "category"
)]
pub async fn get_category(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<CategoryResponse>, AppError> {
    let service = CategoryService::new(state);
    let res = service.get_category(id).await?;
    Ok(Json(res))
}

#[utoipa::path(
    put,
    path = "/categories/{id}",
    params(
        ("id" = Uuid, Path, description = "Category ID")
    ),
    request_body = UpdateCategoryRequest,
    responses(
        (status = 200, description = "Category updated successfully", body = CategoryResponse),
        (status = 400, description = "Validation error or Bad Request"),
        (status = 401, description = "Unauthorized"),
        (status = 404, description = "Category not found"),
        (status = 500, description = "Internal Server Error")
    ),
    tag = "category"
)]
pub async fn update_category(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateCategoryRequest>,
) -> Result<Json<CategoryResponse>, AppError> {
    req.validate()?;
    tracing::info!("User {} updating category {}", auth_user.user_id, id);
    let service = CategoryService::new(state);
    let res = service.update_category(id, req).await?;
    Ok(Json(res))
}

#[utoipa::path(
    delete,
    path = "/categories/{id}",
    params(
        ("id" = Uuid, Path, description = "Category ID")
    ),
    responses(
        (status = 200, description = "Category deleted successfully"),
        (status = 401, description = "Unauthorized"),
        (status = 404, description = "Category not found"),
        (status = 500, description = "Internal Server Error")
    ),
    tag = "category"
)]
pub async fn delete_category(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<(), AppError> {
    tracing::info!("User {} deleting category {}", auth_user.user_id, id);
    let service = CategoryService::new(state);
    service.delete_category(id).await?;
    Ok(())
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/categories", post(create_category).get(get_categories))
        .route(
            "/categories/{id}",
            get(get_category)
                .put(update_category)
                .delete(delete_category),
        )
}
