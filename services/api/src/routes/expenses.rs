use axum::extract::{Path, State};
use axum::Json;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::auth::AuthUser;
use crate::domain::{equal_split, Tier};
use crate::error::{ApiError, ApiResult};
use crate::state::AppState;

#[derive(Debug, Serialize)]
pub struct ExpenseDto {
    pub id: Uuid,
    pub amount: Decimal,
    pub currency: String,
    pub description: String,
    pub paid_by: Uuid,
    pub category_id: Option<Uuid>,
    pub occurred_at: OffsetDateTime,
    pub shares: Vec<ShareDto>,
}

#[derive(Debug, Serialize)]
pub struct ShareDto {
    pub user_id: Uuid,
    pub share_amount: Decimal,
}

pub async fn list(
    State(state): State<AppState>,
    user: AuthUser,
    Path(list_id): Path<Uuid>,
) -> ApiResult<Json<Vec<ExpenseDto>>> {
    assert_member(&state, user.id, list_id).await?;

    let rows = sqlx::query!(
        r#"
        select id, amount, currency, description, paid_by, category_id, occurred_at
        from expenses
        where list_id = $1
        order by occurred_at desc
        "#,
        list_id
    )
    .fetch_all(&state.db)
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        let shares = sqlx::query!(
            r#"select user_id, share_amount from expense_shares where expense_id = $1"#,
            r.id
        )
        .fetch_all(&state.db)
        .await?;
        out.push(ExpenseDto {
            id: r.id,
            amount: r.amount,
            currency: r.currency,
            description: r.description,
            paid_by: r.paid_by,
            category_id: r.category_id,
            occurred_at: r.occurred_at,
            shares: shares
                .into_iter()
                .map(|s| ShareDto {
                    user_id: s.user_id,
                    share_amount: s.share_amount,
                })
                .collect(),
        });
    }
    Ok(Json(out))
}

#[derive(Debug, Deserialize)]
pub struct CreateExpense {
    pub amount: Decimal,
    pub currency: String,
    pub description: Option<String>,
    pub paid_by: Option<Uuid>,
    pub category_id: Option<Uuid>,
    pub occurred_at: Option<OffsetDateTime>,
    /// When None, defaults to an equal split among all list members.
    /// When Some, must contain `user_id` keys that are members of the list.
    pub shares: Option<Vec<ShareInput>>,
}

#[derive(Debug, Deserialize)]
pub struct ShareInput {
    pub user_id: Uuid,
    pub share_amount: Decimal,
}

pub async fn create(
    State(state): State<AppState>,
    user: AuthUser,
    Path(list_id): Path<Uuid>,
    Json(body): Json<CreateExpense>,
) -> ApiResult<Json<ExpenseDto>> {
    assert_member(&state, user.id, list_id).await?;
    if body.amount <= Decimal::ZERO {
        return Err(ApiError::BadRequest("amount must be positive".into()));
    }

    // Tier check (matches the DB trigger; this just gives a nicer error)
    let tier: Tier = sqlx::query_scalar!(
        r#"
        select s.tier as "tier: Tier"
        from expense_lists l
        join subscriptions s on s.user_id = l.owner_id
        where l.id = $1
        "#,
        list_id
    )
    .fetch_one(&state.db)
    .await?;
    if !tier.supports_currency(&body.currency) {
        return Err(ApiError::BadRequest(format!(
            "currency {} requires Pro tier",
            body.currency
        )));
    }

    let paid_by = body.paid_by.unwrap_or(user.id);
    let occurred_at = body.occurred_at.unwrap_or_else(OffsetDateTime::now_utc);
    let description = body.description.unwrap_or_default();

    let mut tx = state.db.begin().await?;

    let expense = sqlx::query!(
        r#"
        insert into expenses (list_id, paid_by, amount, currency, category_id, description, occurred_at, created_by)
        values ($1, $2, $3, $4, $5, $6, $7, $8)
        returning id, amount, currency, description, paid_by, category_id, occurred_at
        "#,
        list_id,
        paid_by,
        body.amount,
        body.currency,
        body.category_id,
        description,
        occurred_at,
        user.id
    )
    .fetch_one(&mut *tx)
    .await?;

    let shares = match body.shares {
        Some(custom) if !custom.is_empty() => {
            // Custom shares must sum to amount (within rounding); validate.
            let sum: Decimal = custom.iter().map(|s| s.share_amount).sum();
            if (sum - body.amount).abs() > Decimal::new(1, 4) {
                return Err(ApiError::BadRequest("shares must sum to amount".into()));
            }
            custom
                .into_iter()
                .map(|s| (s.user_id, s.share_amount))
                .collect::<Vec<_>>()
        }
        _ => {
            let members: Vec<Uuid> = sqlx::query_scalar!(
                r#"select user_id from expense_list_members where list_id = $1"#,
                list_id
            )
            .fetch_all(&mut *tx)
            .await?;
            equal_split(body.amount, &members)
        }
    };

    for (uid, share) in &shares {
        sqlx::query!(
            r#"insert into expense_shares (expense_id, user_id, share_amount) values ($1, $2, $3)"#,
            expense.id,
            uid,
            share
        )
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    Ok(Json(ExpenseDto {
        id: expense.id,
        amount: expense.amount,
        currency: expense.currency,
        description: expense.description,
        paid_by: expense.paid_by,
        category_id: expense.category_id,
        occurred_at: expense.occurred_at,
        shares: shares
            .into_iter()
            .map(|(user_id, share_amount)| ShareDto { user_id, share_amount })
            .collect(),
    }))
}

async fn assert_member(state: &AppState, user_id: Uuid, list_id: Uuid) -> ApiResult<()> {
    let is_member: bool = sqlx::query_scalar!(
        r#"select exists(select 1 from expense_list_members where list_id = $1 and user_id = $2) as "v!""#,
        list_id,
        user_id
    )
    .fetch_one(&state.db)
    .await?;
    if !is_member {
        return Err(ApiError::Forbidden);
    }
    Ok(())
}
