//! Export of an approved project.

use axum::extract::{Path, Query, State};
use axum::http::{HeaderValue, header};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use time::OffsetDateTime;
use utoipa::IntoParams;
use uuid::Uuid;

use super::{lock_project, move_project, sign_not_found};
use crate::AppState;
use crate::auth::Caller;
use crate::db::begin_for;
use crate::engine;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::export::{ExportDocument, ExportSign, renderer_for};
use crate::models::{ExportFormat, ProjectStatus, Script, SignKind};
use crate::state::ProjectAction;

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ExportQuery {
    /// Output format. Only `json` is available in this build.
    pub format: Option<ExportFormat>,
}

/// Export an approved project. Each sign carries its rule version and the
/// reviewer who approved it. The export is recorded in `exports`.
#[utoipa::path(
    post, path = "/api/v1/projects/{id}/exports", tag = "ekspor",
    params(("id" = Uuid, Path), ExportQuery),
    responses(
        (status = 200, body = ExportDocument, content_type = "application/json",
         headers(("x-export-id" = String, description = "Id of the export row"))),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody),
        (status = 422, body = ErrorBody),
    ),
    security(("kunci_api" = []))
)]
pub async fn export_project(
    State(state): State<AppState>,
    caller: Caller,
    Path(id): Path<Uuid>,
    Query(query): Query<ExportQuery>,
) -> ApiResult<Response> {
    let format = query.format.unwrap_or(ExportFormat::Json);
    let renderer = renderer_for(format).ok_or_else(|| {
        ApiError::unprocessable(
            "format_belum_tersedia",
            "Format ekspor ini belum tersedia. Gunakan format json.",
        )
    })?;
    let mut tx = begin_for(&state.pool, &caller).await?;
    let mut project = lock_project(&mut tx, id).await?;
    if !matches!(project.status, ProjectStatus::Approved | ProjectStatus::Exported) {
        return Err(ApiError::conflict(
            "proyek_belum_disetujui",
            format!(
                "Proyek berstatus \"{}\" belum bisa diekspor. Semua papan harus disetujui lebih dulu.",
                project.status.label()
            ),
        ));
    }
    let organisation = sqlx::query_scalar!("select name from orgs where id = $1", caller.org_id)
        .fetch_one(&mut *tx)
        .await?;
    // The latest approving review per sign names the reviewer.
    let signs = sqlx::query!(
        r#"select s.position, s.latin, s.aksara, s.kind as "kind: SignKind",
                  rs.version, rs.guideline,
                  u.display_name as "approved_by!", r.created_at as "approved_at!"
           from signs s
           join rule_sets rs on rs.id = s.rule_set_id
           join lateral (
             select reviewer_id, created_at from reviews
             where sign_id = s.id and verdict = 'setujui'
             order by created_at desc, id desc limit 1
           ) r on true
           join users u on u.id = r.reviewer_id
           where s.project_id = $1
           order by s.position"#,
        id
    )
    .fetch_all(&mut *tx)
    .await?;
    let sign_count = i32::try_from(signs.len()).map_err(|_| ApiError::internal())?;
    let export_id = sqlx::query_scalar!(
        "insert into exports (org_id, project_id, format, storage_key, sign_count, created_by)
         values ($1, $2, $3, null, $4, $5) returning id",
        caller.org_id,
        id,
        format as ExportFormat,
        sign_count,
        caller.user_id
    )
    .fetch_one(&mut *tx)
    .await?;
    move_project(&mut tx, &caller, &mut project, ProjectAction::Export, "Diekspor").await?;

    let doc = ExportDocument {
        export_id,
        project_id: project.id,
        project_name: project.name,
        client_name: project.client_name,
        organisation,
        script: project.script,
        exported_at: OffsetDateTime::now_utc(),
        core_version: nawala_core::VERSION.to_owned(),
        signs: signs
            .into_iter()
            .map(|s| ExportSign {
                svg: engine::render_svg(project.script, s.kind, &s.latin, &s.aksara),
                position: s.position,
                latin: s.latin,
                aksara: s.aksara,
                kind: s.kind,
                rule_version: s.version,
                guideline: s.guideline,
                approved_by: s.approved_by,
                approved_at: s.approved_at,
            })
            .collect(),
    };
    let output = renderer.render(&doc).map_err(|err| {
        tracing::error!(%err, "export render failed");
        ApiError::internal()
    })?;
    tx.commit().await?;
    tracing::info!(project = %id, export = %export_id, "project exported");
    let disposition = format!(
        "attachment; filename=\"papan-{}.{}\"",
        project.id, output.file_extension
    );
    let mut response = ([(header::CONTENT_TYPE, output.content_type)], output.bytes).into_response();
    let headers = response.headers_mut();
    if let Ok(v) = HeaderValue::from_str(&disposition) {
        headers.insert(header::CONTENT_DISPOSITION, v);
    }
    if let Ok(v) = HeaderValue::from_str(&export_id.to_string()) {
        headers.insert("x-export-id", v);
    }
    Ok(response)
}

/// Signboard preview of one sign as SVG, at the board size of its kind.
/// Works in any status, so writers and reviewers see the board before
/// approval; the export carries the same SVG for approved signs.
#[utoipa::path(
    get, path = "/api/v1/projects/{id}/signs/{sign_id}/svg", tag = "ekspor",
    params(("id" = Uuid, Path), ("sign_id" = Uuid, Path)),
    responses(
        (status = 200, body = String, content_type = "image/svg+xml"),
        (status = 404, body = ErrorBody),
    ),
    security(("kunci_api" = []))
)]
pub async fn sign_svg(
    State(state): State<AppState>,
    caller: Caller,
    Path((id, sign_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Response> {
    let mut tx = begin_for(&state.pool, &caller).await?;
    let sign = sqlx::query!(
        r#"select s.latin, s.aksara, s.kind as "kind: SignKind", p.script as "script: Script"
           from signs s join projects p on p.id = s.project_id
           where s.id = $1 and s.project_id = $2 and p.archived_at is null"#,
        sign_id,
        id
    )
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(sign_not_found)?;
    tx.commit().await?;
    let svg = engine::render_svg(sign.script, sign.kind, &sign.latin, &sign.aksara);
    Ok(([(header::CONTENT_TYPE, "image/svg+xml; charset=utf-8")], svg).into_response())
}
