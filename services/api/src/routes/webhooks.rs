//! Subscription webhooks. Both endpoints are skeletons — signature verification
//! and full event handling come once you have the secrets wired up.

use axum::extract::State;
use axum::http::HeaderMap;
use axum::Json;
use serde_json::{json, Value};

use crate::error::{ApiError, ApiResult};
use crate::state::AppState;

pub async fn stripe(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: String,
) -> ApiResult<Json<Value>> {
    let Some(secret) = state.config.stripe_webhook_secret.as_ref() else {
        return Err(ApiError::BadRequest("stripe webhook not configured".into()));
    };
    let _sig = headers
        .get("stripe-signature")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| ApiError::BadRequest("missing signature".into()))?;
    // TODO: verify signature with `secret` (use the `stripe` crate or implement HMAC-SHA256 over the timestamp + body).
    let _ = secret;
    let event: Value = serde_json::from_str(&body)
        .map_err(|e| ApiError::BadRequest(format!("bad json: {e}")))?;

    // TODO: switch on event["type"] — handle customer.subscription.{created,updated,deleted}
    // and upsert subscriptions(user_id, tier='pro', provider='stripe', external_id, current_period_end).
    tracing::info!(?event, "stripe event received");
    Ok(Json(json!({ "received": true })))
}

pub async fn revenuecat(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: String,
) -> ApiResult<Json<Value>> {
    // RevenueCat sends Authorization: Bearer <shared-secret>
    let Some(expected) = state.config.revenuecat_webhook_secret.as_ref() else {
        return Err(ApiError::BadRequest("revenuecat webhook not configured".into()));
    };
    let auth = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or(ApiError::Unauthorized)?;
    if auth != expected {
        return Err(ApiError::Unauthorized);
    }

    let event: Value = serde_json::from_str(&body)
        .map_err(|e| ApiError::BadRequest(format!("bad json: {e}")))?;
    // TODO: handle INITIAL_PURCHASE, RENEWAL, CANCELLATION, EXPIRATION, etc.
    tracing::info!(?event, "revenuecat event received");
    Ok(Json(json!({ "received": true })))
}
