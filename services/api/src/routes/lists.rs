use axum::extract::{Path, State};
use axum::Json;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::auth::AuthUser;
use crate::domain::Tier;
use crate::error::{ApiError, ApiResult};
use crate::state::AppState;

#[derive(Debug, Serialize)]
pub struct ExpenseListSummary {
    pub id: Uuid,
    pub name: String,
    pub default_currency: String,
    pub archived: bool,
    pub member_count: i64,
    pub updated_at: OffsetDateTime,
}

pub async fn list(
    State(state): State<AppState>,
    user: AuthUser,
) -> ApiResult<Json<Vec<ExpenseListSummary>>> {
    let rows = sqlx::query!(
        r#"
        select l.id, l.name, l.default_currency, l.archived, l.updated_at,
               (select count(*) from expense_list_members m where m.list_id = l.id) as "member_count!"
        from expense_lists l
        join expense_list_members m on m.list_id = l.id
        where m.user_id = $1
        order by l.updated_at desc
        "#,
        user.id
    )
    .fetch_all(&state.db)
    .await?;

    Ok(Json(rows
        .into_iter()
        .map(|r| ExpenseListSummary {
            id: r.id,
            name: r.name,
            default_currency: r.default_currency,
            archived: r.archived,
            member_count: r.member_count,
            updated_at: r.updated_at,
        })
        .collect()))
}

#[derive(Debug, Deserialize)]
pub struct CreateList {
    pub name: String,
    pub default_currency: Option<String>,
}

pub async fn create(
    State(state): State<AppState>,
    user: AuthUser,
    Json(body): Json<CreateList>,
) -> ApiResult<Json<ExpenseListSummary>> {
    if body.name.trim().is_empty() {
        return Err(ApiError::BadRequest("name required".into()));
    }
    let currency = body.default_currency.unwrap_or_else(|| "EUR".into());

    // Tier check (UX-friendly errors). DB trigger is the hard backstop.
    let tier: Tier =
        sqlx::query_scalar!(r#"select tier as "tier: Tier" from subscriptions where user_id = $1"#, user.id)
            .fetch_one(&state.db)
            .await?;
    if !tier.supports_currency(&currency) {
        return Err(ApiError::BadRequest(format!(
            "currency {currency} requires Pro tier"
        )));
    }

    let row = sqlx::query!(
        r#"
        insert into expense_lists (owner_id, name, default_currency)
        values ($1, $2, $3)
        returning id, name, default_currency, archived, updated_at
        "#,
        user.id,
        body.name,
        currency
    )
    .fetch_one(&state.db)
    .await?;

    Ok(Json(ExpenseListSummary {
        id: row.id,
        name: row.name,
        default_currency: row.default_currency,
        archived: row.archived,
        member_count: 1,
        updated_at: row.updated_at,
    }))
}

#[derive(Debug, Serialize)]
pub struct ListDetail {
    pub id: Uuid,
    pub name: String,
    pub default_currency: String,
    pub archived: bool,
    pub owner_id: Uuid,
    pub members: Vec<MemberDto>,
}

#[derive(Debug, Serialize)]
pub struct MemberDto {
    pub user_id: Uuid,
    pub display_name: String,
    pub role: String,
}

pub async fn get(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ListDetail>> {
    assert_member(&state, user.id, id).await?;

    let list = sqlx::query!(
        r#"select id, name, default_currency, archived, owner_id from expense_lists where id = $1"#,
        id
    )
    .fetch_one(&state.db)
    .await?;

    let members = sqlx::query!(
        r#"
        select m.user_id, p.display_name, m.role::text as "role!"
        from expense_list_members m
        join profiles p on p.id = m.user_id
        where m.list_id = $1
        order by m.added_at
        "#,
        id
    )
    .fetch_all(&state.db)
    .await?;

    Ok(Json(ListDetail {
        id: list.id,
        name: list.name,
        default_currency: list.default_currency,
        archived: list.archived,
        owner_id: list.owner_id,
        members: members
            .into_iter()
            .map(|m| MemberDto {
                user_id: m.user_id,
                display_name: m.display_name,
                role: m.role,
            })
            .collect(),
    }))
}

pub async fn archive(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<serde_json::Value>> {
    // Only owner can archive
    let updated = sqlx::query!(
        r#"update expense_lists set archived = true where id = $1 and owner_id = $2"#,
        id,
        user.id
    )
    .execute(&state.db)
    .await?;
    if updated.rows_affected() == 0 {
        return Err(ApiError::Forbidden);
    }
    Ok(Json(serde_json::json!({ "archived": true })))
}

#[derive(Debug, Serialize)]
pub struct BalanceEntry {
    pub user_id: Uuid,
    pub display_name: String,
    pub currency: String,
    /// positive = the user is owed this much; negative = the user owes
    pub net: Decimal,
}

/// Returns per-(user, currency) net balance for the list.
/// Computed from expenses + shares minus settlements.
pub async fn balance(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Vec<BalanceEntry>>> {
    assert_member(&state, user.id, id).await?;

    let rows = sqlx::query!(
        r#"
        with paid as (
            select e.paid_by as user_id, e.currency, sum(e.amount) as total
            from expenses e
            where e.list_id = $1
            group by e.paid_by, e.currency
        ),
        owed as (
            select s.user_id, e.currency, sum(s.share_amount) as total
            from expense_shares s
            join expenses e on e.id = s.expense_id
            where e.list_id = $1
            group by s.user_id, e.currency
        ),
        settled_in as (
            select st.to_user as user_id, st.currency, sum(st.amount) as total
            from settlements st
            where st.list_id = $1
            group by st.to_user, st.currency
        ),
        settled_out as (
            select st.from_user as user_id, st.currency, sum(st.amount) as total
            from settlements st
            where st.list_id = $1
            group by st.from_user, st.currency
        ),
        net as (
            select coalesce(p.user_id, o.user_id) as user_id,
                   coalesce(p.currency, o.currency) as currency,
                   coalesce(p.total, 0) - coalesce(o.total, 0)
                       + coalesce(si.total, 0) - coalesce(so.total, 0) as net
            from paid p
            full outer join owed o
              on o.user_id = p.user_id and o.currency = p.currency
            left join settled_in si
              on si.user_id = coalesce(p.user_id, o.user_id)
             and si.currency = coalesce(p.currency, o.currency)
            left join settled_out so
              on so.user_id = coalesce(p.user_id, o.user_id)
             and so.currency = coalesce(p.currency, o.currency)
        )
        select n.user_id as "user_id!", n.currency as "currency!", n.net as "net!", pr.display_name
        from net n
        join profiles pr on pr.id = n.user_id
        order by n.currency, pr.display_name
        "#,
        id
    )
    .fetch_all(&state.db)
    .await?;

    Ok(Json(rows
        .into_iter()
        .map(|r| BalanceEntry {
            user_id: r.user_id,
            display_name: r.display_name,
            currency: r.currency,
            net: r.net,
        })
        .collect()))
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
