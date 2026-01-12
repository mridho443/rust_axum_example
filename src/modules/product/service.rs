use crate::dtos::product::{CreateProductRequest, ProductResponse, UpdateProductRequest};
use crate::error::AppError;
use crate::modules::product::repository::ProductRepository;
use crate::state::AppState;
use uuid::Uuid;

pub struct ProductService {
    repo: ProductRepository,
}

impl ProductService {
    pub fn new(state: AppState) -> Self {
        Self {
            repo: ProductRepository::new(state.db),
        }
    }

    pub async fn create_product(
        &self,
        req: CreateProductRequest,
    ) -> Result<ProductResponse, AppError> {
        let product = self
            .repo
            .create(req.category_id, &req.name, req.price, req.description)
            .await?;
        Ok(self.map_to_response(product))
    }

    pub async fn get_all_products(&self) -> Result<Vec<ProductResponse>, AppError> {
        let products = self.repo.find_all().await?;
        Ok(products
            .into_iter()
            .map(|p| self.map_to_response(p))
            .collect())
    }

    pub async fn get_product(&self, id: Uuid) -> Result<ProductResponse, AppError> {
        let product = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or(AppError::NotFound("Product not found".to_string()))?;
        Ok(self.map_to_response(product))
    }

    pub async fn update_product(
        &self,
        id: Uuid,
        req: UpdateProductRequest,
    ) -> Result<ProductResponse, AppError> {
        let current = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or(AppError::NotFound("Product not found".to_string()))?;

        let category_id = req.category_id.unwrap_or(current.category_id);
        let name = req.name.unwrap_or(current.name);
        let price = req.price.unwrap_or(current.price);
        let description = req.description.or(current.description);

        let product = self
            .repo
            .update(id, category_id, name, price, description)
            .await?;
        Ok(self.map_to_response(product))
    }

    pub async fn delete_product(&self, id: Uuid) -> Result<(), AppError> {
        self.repo.delete(id).await
    }

    fn map_to_response(&self, p: crate::modules::product::models::Product) -> ProductResponse {
        ProductResponse {
            id: p.id,
            category_id: p.category_id,
            name: p.name,
            price: p.price,
            description: p.description,
            created_at: p.created_at,
            updated_at: p.updated_at,
        }
    }
}
