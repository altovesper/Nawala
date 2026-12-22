//! Projects: create, list, detail, rename, archive, submit, history.

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use serde_json::json;
use uuid::Uuid;

use super::{lock_project, move_project, project_not_found, record_sign_status};
use crate::AppState;
use crate::auth::Caller;
use crate::db::{Tx, begin_for};
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::models::{
    CreateProject, EventView, PageQuery, Paged, Person, ProjectDetail, ProjectStatus, ProjectSummary, Script,
    SignStatus, StatusCount, UpdateProject,
};
use crate::state::{ProjectAction, SignAction, next_sign_status};

const NAME_MAX: usize = 200;

fn clean_name(name: &str) -> ApiResult<String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > NAME_MAX {
        return Err(ApiError::unprocessable(
            "nama_proyek_tidak_valid",
            format!("Nama proyek wajib diisi, paling panjang {NAME_MAX} karakter."),
        ));
    }
    Ok(name.to_owned())
}

fn clean_optional(value: Option<String>) -> Option<String> {
    value.map(|v| v.trim().to_owned()).filter(|v| !v.is_empty())
}

pub(crate) async fn project_summary(tx: &mut Tx, id: Uuid) -> ApiResult<ProjectSummary> {
    let row = sqlx::query!(
        r#"select p.id, p.name, p.client_name, p.script as "script: Script",
                  p.status as "status: ProjectStatus", p.created_at, p.updated_at,
                  (select count(*) from signs s where s.project_id = p.id) as "sign_count!"
           from projects p where p.id = $1 and p.archived_at is null"#,
        id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or_else(project_not_found)?;
    Ok(ProjectSummary {
        id: row.id,
        name: row.name,
        client_name: row.client_name,
        script: row.script,
        status: row.status,
        status_label: row.status.label(),
        sign_count: row.sign_count,
        created_at: row.created_at,
        updated_at: row.updated_at,
    })
}

/// Create a project in draft.
#[utoipa::path(
    post, path = "/api/v1/projects", tag = "proyek",
    request_body = CreateProject,
    responses(
        (status = 201, body = ProjectSummary),
        (status = 403, body = ErrorBody),
        (status = 422, body = ErrorBody),
    ),
    security(("kunci_api" = []))
)]
pub async fn create_project(
    State(state): State<AppState>,
    caller: Caller,
    Json(body): Json<CreateProject>,
) -> ApiResult<(StatusCode, Json<ProjectSummary>)> {
    caller.require_writer()?;
    let name = clean_name(&body.name)?;
    let mut tx = begin_for(&state.pool, &caller).await?;
    let script = match body.script {
        Some(s) => s,
        None => {
            sqlx::query_scalar!(
                r#"select default_script as "s: Script" from orgs where id = $1"#,
                caller.org_id
            )
            .fetch_one(&mut *tx)
            .await?
        }
    };
    let id = sqlx::query_scalar!(
        "insert into projects (org_id, name, client_name, script, created_by)
         values ($1, $2, $3, $4, $5) returning id",
        caller.org_id,
        name,
        clean_optional(body.client_name),
        script as Script,
        caller.user_id
    )
    .fetch_one(&mut *tx)
    .await?;
    sqlx::query!(
        "insert into project_events (org_id, project_id, actor_id, from_status, to_status, reason)
         values ($1, $2, $3, null, 'draft', 'Proyek dibuat')",
        caller.org_id,
        id,
        caller.user_id
    )
    .execute(&mut *tx)
    .await?;
    let summary = project_summary(&mut tx, id).await?;
    tx.commit().await?;
    tracing::info!(project = %id, "project created");
    Ok((StatusCode::CREATED, Json(summary)))
}

/// List projects, newest first. Five per page unless `per_page` says otherwise.
#[utoipa::path(
    get, path = "/api/v1/projects", tag = "proyek",
    params(PageQuery),
    responses((status = 200, body = Paged<ProjectSummary>), (status = 401, body = ErrorBody)),
    security(("kunci_api" = []))
)]
pub async fn list_projects(
    State(state): State<AppState>,
    caller: Caller,
    Query(query): Query<PageQuery>,
) -> ApiResult<Json<Paged<ProjectSummary>>> {
    let page = query.resolve();
    let mut tx = begin_for(&state.pool, &caller).await?;
    let total = sqlx::query_scalar!(r#"select count(*) as "n!" from projects where archived_at is null"#)
        .fetch_one(&mut *tx)
        .await?;
    let rows = sqlx::query!(
        r#"select p.id, p.name, p.client_name, p.script as "script: Script",
                  p.status as "status: ProjectStatus", p.created_at, p.updated_at,
                  (select count(*) from signs s where s.project_id = p.id) as "sign_count!"
           from projects p
           where p.archived_at is null
           order by p.created_at desc, p.id desc
           limit $1 offset $2"#,
        page.limit(),
        page.offset()
    )
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    let items = rows
        .into_iter()
        .map(|r| ProjectSummary {
            id: r.id,
            name: r.name,
            client_name: r.client_name,
            script: r.script,
            status: r.status,
            status_label: r.status.label(),
            sign_count: r.sign_count,
            created_at: r.created_at,
            updated_at: r.updated_at,
        })
        .collect();
    Ok(Json(Paged {
        items,
        page: page.page,
        per_page: page.per_page,
        total,
    }))
}

/// Project detail with sign counts per status.
#[utoipa::path(
    get, path = "/api/v1/projects/{id}", tag = "proyek",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = ProjectDetail), (status = 404, body = ErrorBody)),
    security(("kunci_api" = []))
)]
pub async fn get_project(
    State(state): State<AppState>,
    caller: Caller,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ProjectDetail>> {
    let mut tx = begin_for(&state.pool, &caller).await?;
    let project = project_summary(&mut tx, id).await?;
    let creator = sqlx::query_as!(
        Person,
        "select u.id, u.display_name from projects p join users u on u.id = p.created_by
         where p.id = $1",
        id
    )
    .fetch_one(&mut *tx)
    .await?;
    let counts = sqlx::query!(
        r#"select status as "status: SignStatus", count(*) as "count!"
           from signs where project_id = $1 group by status"#,
        id
    )
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    let mut sign_counts: Vec<StatusCount> = counts
        .into_iter()
        .map(|c| StatusCount {
            status: c.status,
            label: c.status.label(),
            count: c.count,
        })
        .collect();
    sign_counts.sort_by_key(|c| c.status.priority());
    Ok(Json(ProjectDetail {
        project,
        created_by: creator,
        sign_counts,
    }))
}

/// Rename a project or change its client.
#[utoipa::path(
    patch, path = "/api/v1/projects/{id}", tag = "proyek",
    params(("id" = Uuid, Path)),
    request_body = UpdateProject,
    responses(
        (status = 200, body = ProjectSummary),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody),
    ),
    security(("kunci_api" = []))
)]
pub async fn update_project(
    State(state): State<AppState>,
    caller: Caller,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateProject>,
) -> ApiResult<Json<ProjectSummary>> {
    caller.require_writer()?;
    let name = body.name.as_deref().map(clean_name).transpose()?;
    let mut tx = begin_for(&state.pool, &caller).await?;
    let project = lock_project(&mut tx, id).await?;
    if matches!(project.status, ProjectStatus::Approved | ProjectStatus::Exported) {
        return Err(ApiError::conflict(
            "proyek_terkunci",
            "Proyek yang sudah disetujui tidak bisa diubah.",
        ));
    }
    sqlx::query!(
        "update projects set name = coalesce($2, name),
                client_name = case when $3 then $4 else client_name end
         where id = $1",
        id,
        name,
        body.client_name.is_some(),
        clean_optional(body.client_name)
    )
    .execute(&mut *tx)
    .await?;
    let summary = project_summary(&mut tx, id).await?;
    tx.commit().await?;
    Ok(Json(summary))
}

/// Archive a project. Its signs, reviews and history are kept.
#[utoipa::path(
    delete, path = "/api/v1/projects/{id}", tag = "proyek",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = 404, body = ErrorBody)),
    security(("kunci_api" = []))
)]
pub async fn archive_project(
    State(state): State<AppState>,
    caller: Caller,
    Path(id): Path<Uuid>,
) -> ApiResult<StatusCode> {
    caller.require_writer()?;
    let mut tx = begin_for(&state.pool, &caller).await?;
    let project = lock_project(&mut tx, id).await?;
    sqlx::query!("update projects set archived_at = now() where id = $1", id)
        .execute(&mut *tx)
        .await?;
    sqlx::query!(
        "insert into audit_logs (org_id, actor_id, action, detail) values ($1, $2, 'project.archive', $3)",
        caller.org_id,
        caller.user_id,
        json!({ "project_id": id, "name": project.name })
    )
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Submit a draft for review. Every sign must be "siap" (or already approved).
#[utoipa::path(
    post, path = "/api/v1/projects/{id}/submit", tag = "proyek",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ProjectSummary),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody),
    ),
    security(("kunci_api" = []))
)]
pub async fn submit_project(
    State(state): State<AppState>,
    caller: Caller,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<ProjectSummary>> {
    caller.require_writer()?;
    let mut tx = begin_for(&state.pool, &caller).await?;
    let mut project = lock_project(&mut tx, id).await?;
    let signs = sqlx::query!(
        r#"select id, status as "status: SignStatus" from signs
           where project_id = $1 order by position for update"#,
        id
    )
    .fetch_all(&mut *tx)
    .await?;
    if signs.is_empty() {
        return Err(ApiError::conflict(
            "proyek_kosong",
            "Proyek belum berisi papan. Unggah daftar nama terlebih dahulu.",
        ));
    }
    let open = signs
        .iter()
        .filter(|s| !matches!(s.status, SignStatus::Siap | SignStatus::Disetujui))
        .count();
    if open > 0 {
        return Err(ApiError::conflict(
            "papan_belum_siap",
            format!("{open} papan masih perlu cek atau revisi. Selesaikan pilihannya sebelum mengajukan."),
        ));
    }
    move_project(
        &mut tx,
        &caller,
        &mut project,
        ProjectAction::Submit,
        "Diajukan untuk ditinjau",
    )
    .await?;
    for sign in signs.iter().filter(|s| s.status == SignStatus::Siap) {
        let to = next_sign_status(sign.status, SignAction::Submit).map_err(|_| ApiError::internal())?;
        record_sign_status(
            &mut tx,
            &caller,
            sign.id,
            Some(sign.status),
            to,
            "Diajukan bersama proyek",
        )
        .await?;
    }
    let summary = project_summary(&mut tx, id).await?;
    tx.commit().await?;
    tracing::info!(project = %id, "project submitted");
    Ok(Json(summary))
}

/// Status history of a project, oldest first.
#[utoipa::path(
    get, path = "/api/v1/projects/{id}/events", tag = "proyek",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = Vec<EventView>), (status = 404, body = ErrorBody)),
    security(("kunci_api" = []))
)]
pub async fn list_events(
    State(state): State<AppState>,
    caller: Caller,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Vec<EventView>>> {
    let mut tx = begin_for(&state.pool, &caller).await?;
    project_summary(&mut tx, id).await?;
    let rows = sqlx::query!(
        r#"select e.id, e.actor_id, u.display_name,
                  e.from_status as "from_status: ProjectStatus",
                  e.to_status as "to_status: ProjectStatus",
                  e.reason, e.created_at
           from project_events e join users u on u.id = e.actor_id
           where e.project_id = $1 order by e.created_at, e.id"#,
        id
    )
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(Json(
        rows.into_iter()
            .map(|r| EventView {
                id: r.id,
                actor: Person {
                    id: r.actor_id,
                    display_name: r.display_name,
                },
                from_status: r.from_status,
                to_status: r.to_status,
                reason: r.reason,
                created_at: r.created_at,
            })
            .collect(),
    ))
}
