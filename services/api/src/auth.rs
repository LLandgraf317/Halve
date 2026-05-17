use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::http::HeaderMap;
use jsonwebtoken::{decode, DecodingKey, Validation};
use serde::Deserialize;
use uuid::Uuid;

use crate::error::ApiError;
use crate::state::AppState;

/// Supabase-issued JWT payload (HS256 by default).
#[derive(Debug, Deserialize)]
pub struct SupabaseClaims {
    pub sub: Uuid,
    pub email: Option<String>,
    pub role: String,
    pub exp: i64,
}

/// Authenticated caller. Extract this from any handler that requires auth.
#[derive(Debug, Clone)]
pub struct AuthUser {
    pub id: Uuid,
    pub email: Option<String>,
}

impl<S> FromRequestParts<S> for AuthUser
where
    AppState: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let app_state = AppState::from_ref(state);
        let token = bearer_token(&parts.headers).ok_or(ApiError::Unauthorized)?;

        let mut validation = Validation::new(jsonwebtoken::Algorithm::HS256);
        // Supabase tokens carry the standard `aud: "authenticated"` for signed-in users.
        validation.set_audience(&["authenticated"]);

        let key = DecodingKey::from_secret(app_state.config.supabase_jwt_secret.as_bytes());
        let data = decode::<SupabaseClaims>(token, &key, &validation)
            .map_err(|_| ApiError::Unauthorized)?;

        Ok(AuthUser {
            id: data.claims.sub,
            email: data.claims.email,
        })
    }
}

use axum::extract::FromRef;

fn bearer_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(axum::http::header::AUTHORIZATION)?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
        .map(str::trim)
}
