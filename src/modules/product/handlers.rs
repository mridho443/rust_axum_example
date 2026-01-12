use crate::dtos::product::{CreateProductRequest, ProductResponse, UpdateProductRequest};
use crate::error::AppError;
use crate::extractors::AuthUser;
use crate::modules::product::service::ProductService;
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
    path = "/products",
    request_body = CreateProductRequest,
    responses(
        (status = 200, description = "Product created successfully", body = ProductResponse),
        (status = 400, description = "Validation error or Bad Request"),
        (status = 401, description = "Unauthorized"),
        (status = 500, description = "Internal Server Error")
    ),
    tag = "product"
)]
pub async fn create_product(
    State(state): State<AppState>,
    _: AuthUser,
    Json(req): Json<CreateProductRequest>,
) -> Result<Json<ProductResponse>, AppError> {
    req.validate()?;
    let service = ProductService::new(state);
    let res = service.create_product(req).await?;
    Ok(Json(res))
}

#[utoipa::path(
    get,
    path = "/products",
    responses(
        (status = 200, description = "List of all products", body = Vec<ProductResponse>),
        (status = 500, description = "Internal Server Error")
    ),
    tag = "product"
)]
pub async fn get_products(
    State(state): State<AppState>,
) -> Result<Json<Vec<ProductResponse>>, AppError> {
    let service = ProductService::new(state);
    let res = service.get_all_products().await?;
    Ok(Json(res))
}

#[utoipa::path(
    get,
    path = "/products/{id}",
    params(
        ("id" = Uuid, Path, description = "Product ID")
    ),
    responses(
        (status = 200, description = "Product details", body = ProductResponse),
        (status = 404, description = "Product not found"),
        (status = 500, description = "Internal Server Error")
    ),
    tag = "product"
)]
pub async fn get_product(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ProductResponse>, AppError> {
    let service = ProductService::new(state);
    let res = service.get_product(id).await?;
    Ok(Json(res))
}

#[utoipa::path(
    put,
    path = "/products/{id}",
    params(
        ("id" = Uuid, Path, description = "Product ID")
    ),
    request_body = UpdateProductRequest,
    responses(
        (status = 200, description = "Product updated successfully", body = ProductResponse),
        (status = 400, description = "Validation error or Bad Request"),
        (status = 401, description = "Unauthorized"),
        (status = 404, description = "Product not found"),
        (status = 500, description = "Internal Server Error")
    ),
    tag = "product"
)]
pub async fn update_product(
    State(state): State<AppState>,
    _: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateProductRequest>,
) -> Result<Json<ProductResponse>, AppError> {
    req.validate()?;
    let service = ProductService::new(state);
    let res = service.update_product(id, req).await?;
    Ok(Json(res))
}

#[utoipa::path(
    delete,
    path = "/products/{id}",
    params(
        ("id" = Uuid, Path, description = "Product ID")
    ),
    responses(
        (status = 200, description = "Product deleted successfully"),
        (status = 401, description = "Unauthorized"),
        (status = 404, description = "Product not found"),
        (status = 500, description = "Internal Server Error")
    ),
    tag = "product"
)]
pub async fn delete_product(
    State(state): State<AppState>,
    _: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<(), AppError> {
    let service = ProductService::new(state);
    service.delete_product(id).await?;
    Ok(())
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/products", post(create_product).get(get_products))
        .route(
            "/products/{id}",
            get(get_product).put(update_product).delete(delete_product),
        )
}
