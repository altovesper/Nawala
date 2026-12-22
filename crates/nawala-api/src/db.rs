//! Transactions scoped to one organisation.

use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::auth::Caller;
use crate::error::ApiError;

pub type Tx = Transaction<'static, Postgres>;

/// Begins a transaction that runs as `nawala_app` with `app.org_id` set, so
/// Row-Level Security limits every statement to the caller's organisation.
/// Both settings are local and end with the transaction.
///
/// # Errors
/// When the database is unreachable.
pub async fn begin_for(pool: &PgPool, caller: &Caller) -> Result<Tx, ApiError> {
    begin_for_org(pool, caller.org_id).await
}

/// Same as [`begin_for`], by organisation id.
///
/// # Errors
/// When the database is unreachable.
pub async fn begin_for_org(pool: &PgPool, org_id: Uuid) -> Result<Tx, ApiError> {
    let mut tx = pool.begin().await?;
    sqlx::query("set local role nawala_app").execute(&mut *tx).await?;
    sqlx::query("select set_config('app.org_id', $1, true)")
        .bind(org_id.to_string())
        .execute(&mut *tx)
        .await?;
    Ok(tx)
}
