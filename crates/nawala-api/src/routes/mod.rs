//! HTTP handlers under `/api/v1`.
//!
//! Every handler fails with an [`ApiError`], whose body and status codes are
//! listed per endpoint in the `OpenAPI` document; a transaction is one
//! readable block, so long handlers are not split for line counts.
#![allow(clippy::missing_errors_doc, clippy::too_many_lines)]

use axum::Json;
use axum::Router;
use axum::routing::{get, patch, post};
use uuid::Uuid;

use crate::AppState;
use crate::auth::Caller;
use crate::db::Tx;
use crate::error::{ApiError, ApiResult};
use crate::models::{Health, ProjectStatus, Script, SignStatus};
use crate::state::{InvalidTransition, ProjectAction, next_project_status};

pub mod exports;
pub mod projects;
pub mod signs;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/health", get(health))
        .route(
            "/projects",
            get(projects::list_projects).post(projects::create_project),
        )
        .route(
            "/projects/{id}",
            get(projects::get_project)
                .patch(projects::update_project)
                .delete(projects::archive_project),
        )
        .route(
            "/projects/{id}/signs",
            get(signs::list_signs).post(signs::upload_signs),
        )
        .route("/projects/{id}/submit", post(projects::submit_project))
        .route("/projects/{id}/events", get(projects::list_events))
        .route("/projects/{id}/exports", post(exports::export_project))
        .route("/projects/{id}/signs/{sign_id}/svg", get(exports::sign_svg))
        .route("/signs/{id}", get(signs::get_sign).patch(signs::update_sign))
        .route("/signs/{id}/choices/{choice_id}", patch(signs::update_choice))
        .route("/signs/{id}/review", post(signs::review_sign))
}

/// Liveness and core version. No key needed.
#[utoipa::path(
    get, path = "/api/v1/health", tag = "sistem",
    responses((status = 200, body = Health))
)]
pub async fn health() -> Json<Health> {
    Json(Health {
        status: "ok",
        core_version: nawala_core::VERSION,
    })
}

/// A project row locked for the rest of the transaction.
#[derive(Debug)]
pub(crate) struct LockedProject {
    pub id: Uuid,
    pub name: String,
    pub client_name: Option<String>,
    pub script: Script,
    pub status: ProjectStatus,
    pub created_by: Uuid,
}

pub(crate) fn project_not_found() -> ApiError {
    ApiError::not_found(
        "proyek_tidak_ditemukan",
        "Proyek tidak ditemukan atau bukan milik organisasi ini.",
    )
}

pub(crate) fn sign_not_found() -> ApiError {
    ApiError::not_found(
        "papan_tidak_ditemukan",
        "Papan tidak ditemukan atau bukan milik organisasi ini.",
    )
}

pub(crate) async fn lock_project(tx: &mut Tx, id: Uuid) -> ApiResult<LockedProject> {
    sqlx::query_as!(
        LockedProject,
        r#"select id, name, client_name, script as "script: Script",
                  status as "status: ProjectStatus", created_by
           from projects where id = $1 and archived_at is null
           for update"#,
        id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or_else(project_not_found)
}

pub(crate) fn project_transition_error(err: InvalidTransition<ProjectStatus, ProjectAction>) -> ApiError {
    let wanted = match err.action {
        ProjectAction::Submit => "diajukan",
        ProjectAction::StartReview => "mulai ditinjau",
        ProjectAction::Approve => "disetujui",
        ProjectAction::ReturnForRevision => "dikembalikan untuk revisi",
        ProjectAction::Export => "diekspor",
    };
    ApiError::conflict(
        "status_proyek_tidak_sesuai",
        format!("Proyek berstatus \"{}\" tidak bisa {wanted}.", err.from.label()),
    )
}

/// Moves a project to its next status and records the event.
pub(crate) async fn move_project(
    tx: &mut Tx,
    caller: &Caller,
    project: &mut LockedProject,
    action: ProjectAction,
    reason: &str,
) -> ApiResult<()> {
    let to = next_project_status(project.status, action).map_err(project_transition_error)?;
    if to == project.status {
        return Ok(());
    }
    sqlx::query!(
        "update projects set status = $2 where id = $1",
        project.id,
        to as ProjectStatus
    )
    .execute(&mut **tx)
    .await?;
    sqlx::query!(
        "insert into project_events (org_id, project_id, actor_id, from_status, to_status, reason)
         values ($1, $2, $3, $4, $5, $6)",
        caller.org_id,
        project.id,
        caller.user_id,
        project.status as ProjectStatus,
        to as ProjectStatus,
        reason
    )
    .execute(&mut **tx)
    .await?;
    project.status = to;
    Ok(())
}

/// Writes a sign's new status and its event row.
pub(crate) async fn record_sign_status(
    tx: &mut Tx,
    caller: &Caller,
    sign_id: Uuid,
    from: Option<SignStatus>,
    to: SignStatus,
    reason: &str,
) -> ApiResult<()> {
    if from == Some(to) {
        return Ok(());
    }
    if from.is_some() {
        sqlx::query!(
            "update signs set status = $2 where id = $1",
            sign_id,
            to as SignStatus
        )
        .execute(&mut **tx)
        .await?;
    }
    sqlx::query!(
        "insert into sign_events (org_id, sign_id, actor_id, from_status, to_status, reason)
         values ($1, $2, $3, $4, $5, $6)",
        caller.org_id,
        sign_id,
        caller.user_id,
        from as Option<SignStatus>,
        to as SignStatus,
        reason
    )
    .execute(&mut **tx)
    .await?;
    Ok(())
}
