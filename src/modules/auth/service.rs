use crate::dtos::auth::{AuthResponse, LoginRequest, RegisterRequest, UserResponse};
use crate::error::AppError;
use crate::modules::auth::repository::AuthRepository;
use crate::state::AppState;
use crate::utils::{hash, jwt};
use chrono::Utc;

pub struct AuthService {
    repo: AuthRepository,
    config: crate::config::Config,
}

impl AuthService {
    pub fn new(state: AppState) -> Self {
        Self {
            repo: AuthRepository::new(state.db),
            config: state.config,
        }
    }

    #[tracing::instrument(skip(self))]
    pub async fn register(&self, req: RegisterRequest) -> Result<AuthResponse, AppError> {
        let password_hash = hash::hash_password(&req.password)?;

        let user = self
            .repo
            .create_user(&req.name, &req.email, &password_hash)
            .await?;

        let token = jwt::sign(user.id, &self.config.jwt_secret)?;

        Ok(AuthResponse {
            token,
            user: UserResponse {
                id: user.id,
                name: user.name,
                email: user.email,
                created_at: user.created_at.unwrap_or_else(Utc::now),
                updated_at: user.updated_at.unwrap_or_else(Utc::now),
            },
        })
    }

    #[tracing::instrument(skip(self))]
    pub async fn login(&self, req: LoginRequest) -> Result<AuthResponse, AppError> {
        let user = self
            .repo
            .find_by_email(&req.email)
            .await?
            .ok_or(AppError::Unauthorized("Invalid credentials".to_string()))?;

        if !hash::verify_password(&req.password, &user.password_hash)? {
            return Err(AppError::Unauthorized("Invalid credentials".to_string()));
        }

        let token = jwt::sign(user.id, &self.config.jwt_secret)?;

        Ok(AuthResponse {
            token,
            user: UserResponse {
                id: user.id,
                name: user.name,
                email: user.email,
                created_at: user.created_at.unwrap_or_else(Utc::now),
                updated_at: user.updated_at.unwrap_or_else(Utc::now),
            },
        })
    }
}
