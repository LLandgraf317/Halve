use axum::extract::State;
use axum::Json;
use serde::Serialize;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::auth::AuthUser;
use crate::domain::Tier;
use crate::error::ApiResult;
use crate::state::AppState;

#[derive(Debug, Serialize)]
pub struct MeResponse {
    pub id: Uuid,
    pub email: Option<String>,
    pub display_name: String,
    pub default_currency: String,
    pub locale: String,
    pub tier: Tier,
    pub subscription_period_end: Option<OffsetDateTime>,
}

pub async fn get_me(
    State(state): State<AppState>,
    user: AuthUser,
) -> ApiResult<Json<MeResponse>> {
    let row = sqlx::query!(
        r#"
        select p.display_name, p.default_currency, p.locale,
               s.tier as "tier: Tier",
               s.current_period_end
        from profiles p
        join subscriptions s on s.user_id = p.id
        where p.id = $1
        "#,
        user.id
    )
    .fetch_one(&state.db)
    .await?;

    Ok(Json(MeResponse {
        id: user.id,
        email: user.email,
        display_name: row.display_name,
        default_currency: row.default_currency,
        locale: row.locale,
        tier: row.tier,
        subscription_period_end: row.current_period_end,
    }))
}
