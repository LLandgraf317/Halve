use axum::extract::{Path, State};
use axum::Json;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use time::{Duration, OffsetDateTime};

use crate::auth::AuthUser;
use crate::error::{ApiError, ApiResult};
use crate::state::AppState;

#[derive(Debug, Serialize)]
pub struct FxRate {
    pub base: String,
    pub quote: String,
    pub rate: Decimal,
    pub fetched_at: OffsetDateTime,
}

/// 6-hour cache: returns the cached rate if fresh, otherwise refetches.
const CACHE_TTL_HOURS: i64 = 6;

pub async fn rate(
    State(state): State<AppState>,
    _user: AuthUser,
    Path((base, quote)): Path<(String, String)>,
) -> ApiResult<Json<FxRate>> {
    let base = base.to_uppercase();
    let quote = quote.to_uppercase();
    if base == quote {
        return Ok(Json(FxRate {
            base,
            quote,
            rate: Decimal::ONE,
            fetched_at: OffsetDateTime::now_utc(),
        }));
    }

    if let Some(cached) = sqlx::query!(
        r#"select rate, fetched_at from fx_rate_cache where base = $1 and quote = $2"#,
        base,
        quote
    )
    .fetch_optional(&state.db)
    .await?
    {
        if OffsetDateTime::now_utc() - cached.fetched_at < Duration::hours(CACHE_TTL_HOURS) {
            return Ok(Json(FxRate {
                base: base.clone(),
                quote: quote.clone(),
                rate: cached.rate,
                fetched_at: cached.fetched_at,
            }));
        }
    }

    let fetched = fetch_remote(&state, &base, &quote).await?;
    sqlx::query!(
        r#"
        insert into fx_rate_cache (base, quote, rate, fetched_at)
        values ($1, $2, $3, now())
        on conflict (base, quote) do update set rate = excluded.rate, fetched_at = now()
        "#,
        base,
        quote,
        fetched
    )
    .execute(&state.db)
    .await?;

    Ok(Json(FxRate {
        base,
        quote,
        rate: fetched,
        fetched_at: OffsetDateTime::now_utc(),
    }))
}

#[derive(Debug, Deserialize)]
struct ExchangeHostResponse {
    rates: std::collections::HashMap<String, Decimal>,
}

async fn fetch_remote(state: &AppState, base: &str, quote: &str) -> ApiResult<Decimal> {
    let url = format!(
        "{}?base={}&symbols={}",
        state.config.fx_api_url, base, quote
    );
    let resp = state
        .http
        .get(&url)
        .send()
        .await?
        .error_for_status()?
        .json::<ExchangeHostResponse>()
        .await?;
    resp.rates
        .get(quote)
        .copied()
        .ok_or_else(|| ApiError::Upstream(format!("no rate for {quote}")))
}
