use axum::routing::{get, post};
use axum::Router;

use crate::state::AppState;

pub mod expenses;
pub mod fx;
pub mod health;
pub mod lists;
pub mod me;
pub mod webhooks;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/health", get(health::health))
        .route("/v1/me", get(me::get_me))
        .route("/v1/lists", get(lists::list).post(lists::create))
        .route("/v1/lists/:id", get(lists::get).delete(lists::archive))
        .route(
            "/v1/lists/:id/expenses",
            get(expenses::list).post(expenses::create),
        )
        .route(
            "/v1/lists/:id/balance",
            get(lists::balance),
        )
        .route("/v1/fx/:base/:quote", get(fx::rate))
        .route("/v1/webhooks/stripe", post(webhooks::stripe))
        .route("/v1/webhooks/revenuecat", post(webhooks::revenuecat))
}
