use crate::state::AppState;
use crate::dtos::category::{CreateCategoryRequest, UpdateCategoryRequest, CategoryResponse};
use crate::modules::category::repository::CategoryRepository;
use crate::error::AppError;
use uuid::Uuid;

pub struct CategoryService {
    repo: CategoryRepository,
}

impl CategoryService {
    pub fn new(state: AppState) -> Self {
        Self {
            repo: CategoryRepository::new(state.db),
        }
    }

    pub async fn create_category(&self, req: CreateCategoryRequest) -> Result<CategoryResponse, AppError> {
        let category = self.repo.create(&req.name).await?;
        Ok(CategoryResponse {
            id: category.id,
            name: category.name,
            created_at: category.created_at,
            updated_at: category.updated_at,
        })
    }

    pub async fn get_all_categories(&self) -> Result<Vec<CategoryResponse>, AppError> {
        let categories = self.repo.find_all().await?;
        let res = categories.into_iter().map(|c| CategoryResponse {
            id: c.id,
            name: c.name,
            created_at: c.created_at,
            updated_at: c.updated_at,
        }).collect();
        Ok(res)
    }

    pub async fn get_category(&self, id: Uuid) -> Result<CategoryResponse, AppError> {
        let category = self.repo.find_by_id(id).await?
            .ok_or(AppError::NotFound("Category not found".to_string()))?;
        Ok(CategoryResponse {
            id: category.id,
            name: category.name,
            created_at: category.created_at,
            updated_at: category.updated_at,
        })
    }

    pub async fn update_category(&self, id: Uuid, req: UpdateCategoryRequest) -> Result<CategoryResponse, AppError> {
        let category = self.repo.update(id, &req.name).await?;
        Ok(CategoryResponse {
            id: category.id,
            name: category.name,
            created_at: category.created_at,
            updated_at: category.updated_at,
        })
    }

    pub async fn delete_category(&self, id: Uuid) -> Result<(), AppError> {
        self.repo.delete(id).await
    }
}
