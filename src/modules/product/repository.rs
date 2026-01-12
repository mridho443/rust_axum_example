use crate::error::AppError;
use crate::modules::product::models::Product;
use rust_decimal::Decimal;
use sqlx::PgPool;
use uuid::Uuid;

pub struct ProductRepository {
    pool: PgPool,
}

impl ProductRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(
        &self,
        category_id: Uuid,
        name: &str,
        price: Decimal,
        description: Option<String>,
    ) -> Result<Product, AppError> {
        let product = sqlx::query_as::<_, Product>(
            r#"
            INSERT INTO products (category_id, name, price, description)
            VALUES ($1, $2, $3, $4)
            RETURNING *
            "#,
        )
        .bind(category_id)
        .bind(name)
        .bind(price)
        .bind(description)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| {
            if e.to_string().contains("violates foreign key constraint") {
                AppError::BadRequest("Category does not exist".to_string())
            } else {
                AppError::from(e)
            }
        })?;

        Ok(product)
    }

    pub async fn find_all(&self) -> Result<Vec<Product>, AppError> {
        let products =
            sqlx::query_as::<_, Product>("SELECT * FROM products ORDER BY created_at DESC")
                .fetch_all(&self.pool)
                .await?;
        Ok(products)
    }

    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<Product>, AppError> {
        let product = sqlx::query_as::<_, Product>("SELECT * FROM products WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;
        Ok(product)
    }

    pub async fn update(
        &self,
        id: Uuid,
        category_id: Uuid,
        name: String,
        price: Decimal,
        description: Option<String>,
    ) -> Result<Product, AppError> {
        let product = sqlx::query_as::<_, Product>(
            r#"
            UPDATE products 
            SET category_id = $1, name = $2, price = $3, description = $4, updated_at = NOW()
            WHERE id = $5
            RETURNING *
            "#,
        )
        .bind(category_id)
        .bind(name)
        .bind(price)
        .bind(description)
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| {
            if e.to_string().contains("violates foreign key constraint") {
                AppError::BadRequest("Category does not exist".to_string())
            } else {
                match e {
                    sqlx::Error::RowNotFound => AppError::NotFound("Product not found".to_string()),
                    _ => AppError::from(e),
                }
            }
        })?;
        Ok(product)
    }

    pub async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let result = sqlx::query("DELETE FROM products WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::NotFound("Product not found".to_string()));
        }
        Ok(())
    }
}
