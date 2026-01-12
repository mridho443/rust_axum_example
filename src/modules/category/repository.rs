use sqlx::PgPool;
use uuid::Uuid;
use crate::modules::category::models::Category;
use crate::error::AppError;

pub struct CategoryRepository {
    pool: PgPool,
}

impl CategoryRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, name: &str) -> Result<Category, AppError> {
        let category = sqlx::query_as::<_, Category>(
            "INSERT INTO categories (name) VALUES ($1) RETURNING *"
        )
        .bind(name)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| {
            if e.to_string().contains("categories_name_key") {
                AppError::BadRequest("Category name already exists".to_string())
            } else {
                AppError::from(e)
            }
        })?;

        Ok(category)
    }

    pub async fn find_all(&self) -> Result<Vec<Category>, AppError> {
        let categories = sqlx::query_as::<_, Category>(
            "SELECT * FROM categories ORDER BY name"
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(categories)
    }

    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<Category>, AppError> {
        let category = sqlx::query_as::<_, Category>(
            "SELECT * FROM categories WHERE id = $1"
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(category)
    }

    pub async fn update(&self, id: Uuid, name: &str) -> Result<Category, AppError> {
         let category = sqlx::query_as::<_, Category>(
            "UPDATE categories SET name = $1, updated_at = NOW() WHERE id = $2 RETURNING *"
        )
        .bind(name)
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| {
             if e.to_string().contains("categories_name_key") {
                AppError::BadRequest("Category name already exists".to_string())
            } else {
                match e {
                    sqlx::Error::RowNotFound => AppError::NotFound("Category not found".to_string()),
                    _ => AppError::from(e)
                }
            }
        })?;
        Ok(category)
    }

    pub async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let result = sqlx::query("DELETE FROM categories WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;
        
        if result.rows_affected() == 0 {
            return Err(AppError::NotFound("Category not found".to_string()));
        }
        Ok(())
    }
}
