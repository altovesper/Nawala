//! Signs: CSV upload, list, detail, choice decisions and review.

use std::collections::HashMap;

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use uuid::Uuid;

use super::{
    LockedProject, lock_project, move_project, project_not_found, record_sign_status, sign_not_found,
};
use crate::AppState;
use crate::auth::Caller;
use crate::db::{Tx, begin_for};
use crate::engine::{self, Decision, EngineChoice, EngineFinding, EngineOutput, RuleInfo};
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::models::{
    AmbiguityKind, ChoiceSource, ChoiceView, FindingSeverity, FindingView, PageQuery, Paged, Person,
    ProjectStatus, ReviewOutcome, ReviewRequest, ReviewVerdict, ReviewView, RuleSetView, Script,
    SignConfidence, SignDetail, SignKind, SignStatus, SignSummary, UpdateChoice, UpdateSign, UploadResult,
};
use crate::state::{ProjectAction, SignAction, next_sign_status, project_action_after_review};

const MAX_ROWS: usize = 500;
const LATIN_MAX: usize = 200;
const LISTED_ERRORS: usize = 5;

fn to_i32(n: usize) -> ApiResult<i32> {
    i32::try_from(n).map_err(|_| ApiError::internal())
}

fn engine_error(err: &engine::EngineError) -> ApiError {
    ApiError::unprocessable("aksara_belum_didukung", err.pesan())
}

/// Whether a sign may be "siap": no default choice that needs a person and
/// no finding that is an error (ERD rule 2).
fn is_resolved(choices: &[(AmbiguityKind, ChoiceSource)], findings: &[EngineFinding]) -> bool {
    !choices
        .iter()
        .any(|(kind, source)| *source == ChoiceSource::Bawaan && kind.needs_decision())
        && !findings.iter().any(|f| f.severity == FindingSeverity::Salah)
}

pub(crate) async fn ensure_rule_set(tx: &mut Tx, info: &RuleInfo) -> ApiResult<RuleSetView> {
    sqlx::query!(
        "insert into rule_sets (script, version, guideline, checksum) values ($1, $2, $3, $4)
         on conflict (script, checksum) do nothing",
        info.script as Script,
        info.version,
        info.guideline,
        info.checksum
    )
    .execute(&mut **tx)
    .await?;
    let row = sqlx::query!(
        r#"select id, script as "script: Script", version, guideline
           from rule_sets where script = $1 and checksum = $2"#,
        info.script as Script,
        info.checksum
    )
    .fetch_one(&mut **tx)
    .await?;
    Ok(RuleSetView {
        id: row.id,
        script: row.script,
        version: row.version,
        guideline: row.guideline,
    })
}

async fn insert_findings(
    tx: &mut Tx,
    caller: &Caller,
    sign_id: Uuid,
    findings: &[EngineFinding],
) -> ApiResult<()> {
    for f in findings {
        sqlx::query!(
            "insert into sign_findings (org_id, sign_id, rule_code, severity, aksara_span, message, fix)
             values ($1, $2, $3, $4, int4range($5, $6), $7, $8)",
            caller.org_id,
            sign_id,
            f.rule_code,
            f.severity as FindingSeverity,
            to_i32(f.aksara.start)?,
            to_i32(f.aksara.end)?,
            f.message,
            f.fix
        )
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}

async fn insert_choice(
    tx: &mut Tx,
    caller: &Caller,
    sign_id: Uuid,
    choice: &EngineChoice,
    source: ChoiceSource,
) -> ApiResult<()> {
    sqlx::query!(
        "insert into sign_choices (org_id, sign_id, kind, latin_span, chosen, alternatives, source)
         values ($1, $2, $3, int4range($4, $5), $6, $7, $8)",
        caller.org_id,
        sign_id,
        choice.kind as AmbiguityKind,
        to_i32(choice.latin.start)?,
        to_i32(choice.latin.end)?,
        choice.chosen,
        &choice.alternatives,
        source as ChoiceSource
    )
    .execute(&mut **tx)
    .await?;
    Ok(())
}

struct CsvRow {
    line: u64,
    latin: String,
    kind: SignKind,
}

/// Parses `nama,jenis`. Collects every problem so one upload shows them all.
fn parse_csv(body: &str) -> Result<Vec<CsvRow>, ApiError> {
    let invalid = |pesan: String| ApiError::unprocessable("csv_tidak_valid", pesan);
    let mut reader = csv::ReaderBuilder::new()
        .trim(csv::Trim::All)
        .flexible(true)
        .from_reader(body.trim_start_matches('\u{feff}').as_bytes());
    let headers = reader
        .headers()
        .map_err(|_| invalid("Baris judul CSV tidak bisa dibaca.".into()))?
        .clone();
    let column = |name: &str| headers.iter().position(|h| h.eq_ignore_ascii_case(name));
    let (Some(nama), Some(jenis)) = (column("nama"), column("jenis")) else {
        return Err(invalid(
            "Baris judul CSV wajib memuat kolom \"nama\" dan \"jenis\".".into(),
        ));
    };

    let mut rows = Vec::new();
    let mut problems = Vec::new();
    for record in reader.records() {
        let Ok(record) = record else {
            problems.push("ada baris yang tidak bisa dibaca".to_owned());
            continue;
        };
        let line = record.position().map_or(0, csv::Position::line);
        let latin = record.get(nama).unwrap_or_default();
        let kind_raw = record.get(jenis).unwrap_or_default();
        if latin.is_empty() && kind_raw.is_empty() {
            continue;
        }
        if latin.is_empty() || latin.chars().count() > LATIN_MAX {
            problems.push(format!(
                "baris {line}: nama wajib diisi, paling panjang {LATIN_MAX} karakter"
            ));
            continue;
        }
        let Some(kind) = SignKind::parse(kind_raw) else {
            problems.push(format!(
                "baris {line}: jenis \"{kind_raw}\" tidak dikenal (kantor, usaha, jalan, fasilitas)"
            ));
            continue;
        };
        rows.push(CsvRow {
            line,
            latin: latin.to_owned(),
            kind,
        });
    }
    if !problems.is_empty() {
        let shown = problems
            .iter()
            .take(LISTED_ERRORS)
            .cloned()
            .collect::<Vec<_>>()
            .join("; ");
        let more = problems.len().saturating_sub(LISTED_ERRORS);
        let tail = if more > 0 {
            format!(", dan {more} masalah lain")
        } else {
            String::new()
        };
        return Err(invalid(format!(
            "CSV tidak diunggah: {shown}{tail}. Perbaiki lalu unggah ulang."
        )));
    }
    if rows.is_empty() {
        return Err(invalid("CSV tidak berisi papan.".into()));
    }
    if rows.len() > MAX_ROWS {
        return Err(invalid(format!(
            "Satu unggahan paling banyak {MAX_ROWS} papan; berkas ini berisi {}.",
            rows.len()
        )));
    }
    Ok(rows)
}

/// Upload a CSV with columns `nama,jenis`. Each name is transliterated with
/// the current rule set; names in the glossary use the approved spelling.
#[utoipa::path(
    post, path = "/api/v1/projects/{id}/signs", tag = "papan",
    params(("id" = Uuid, Path)),
    request_body(content = String, content_type = "text/csv",
        example = "nama,jenis\nKantor Desa Sentosa,kantor\nJalan Merdeka,jalan"),
    responses(
        (status = 201, body = UploadResult),
        (status = 409, body = ErrorBody),
        (status = 422, body = ErrorBody),
    ),
    security(("kunci_api" = []))
)]
pub async fn upload_signs(
    State(state): State<AppState>,
    caller: Caller,
    Path(id): Path<Uuid>,
    body: String,
) -> ApiResult<(StatusCode, Json<UploadResult>)> {
    caller.require_writer()?;
    let rows = parse_csv(&body)?;
    let mut tx = begin_for(&state.pool, &caller).await?;
    let project = lock_project(&mut tx, id).await?;
    if project.status != ProjectStatus::Draft {
        return Err(ApiError::conflict(
            "proyek_bukan_draf",
            "Papan hanya bisa ditambahkan saat proyek berstatus Draf.",
        ));
    }
    let info = engine::rule_info(project.script).map_err(|e| engine_error(&e))?;
    let rule_set = ensure_rule_set(&mut tx, &info).await?;
    let glossary: HashMap<String, String> = sqlx::query!(
        "select latin, aksara from glossary_terms where script = $1",
        project.script as Script
    )
    .fetch_all(&mut *tx)
    .await?
    .into_iter()
    .map(|r| (r.latin.to_lowercase(), r.aksara))
    .collect();
    let mut position = sqlx::query_scalar!(
        r#"select coalesce(max(position), 0) as "n!" from signs where project_id = $1"#,
        id
    )
    .fetch_one(&mut *tx)
    .await?;

    let (mut perlu_cek, mut siap) = (0, 0);
    for row in &rows {
        position += 1;
        let out = engine::transliterate(project.script, &row.latin, &[]).map_err(|e| engine_error(&e))?;
        let glossary_aksara = glossary.get(&row.latin.to_lowercase());
        let source = if glossary_aksara.is_some() {
            ChoiceSource::Glosarium
        } else {
            ChoiceSource::Bawaan
        };
        let marks: Vec<_> = out.choices.iter().map(|c| (c.kind, source)).collect();
        let status = if is_resolved(&marks, &out.findings) {
            siap += 1;
            SignStatus::Siap
        } else {
            perlu_cek += 1;
            SignStatus::PerluCek
        };
        let aksara = glossary_aksara.unwrap_or(&out.aksara);
        let sign_id = sqlx::query_scalar!(
            "insert into signs (org_id, project_id, position, latin, aksara, kind, status,
                                confidence, rule_set_id, origin_map)
             values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) returning id",
            caller.org_id,
            id,
            position,
            row.latin,
            aksara,
            row.kind as SignKind,
            status as SignStatus,
            out.confidence as SignConfidence,
            rule_set.id,
            serde_json::to_value(&out.origin_map).map_err(|_| ApiError::internal())?
        )
        .fetch_one(&mut *tx)
        .await?;
        for choice in &out.choices {
            insert_choice(&mut tx, &caller, sign_id, choice, source).await?;
        }
        insert_findings(&mut tx, &caller, sign_id, &out.findings).await?;
        let reason = format!("Diunggah dari CSV, baris {}", row.line);
        record_sign_status(&mut tx, &caller, sign_id, None, status, &reason).await?;
    }
    tx.commit().await?;
    tracing::info!(project = %id, signs = rows.len(), "csv uploaded");
    Ok((
        StatusCode::CREATED,
        Json(UploadResult {
            created: rows.len(),
            perlu_cek,
            siap,
            rule_set,
        }),
    ))
}

async fn sign_summary(tx: &mut Tx, sign_id: Uuid) -> ApiResult<(Uuid, Uuid, SignSummary)> {
    let r = sqlx::query!(
        r#"select s.id, s.project_id, s.rule_set_id, s.position, s.latin, s.aksara,
                  s.kind as "kind: SignKind", s.status as "status: SignStatus",
                  s.confidence as "confidence: SignConfidence",
                  (select count(*) from sign_choices c
                    where c.sign_id = s.id and c.source = 'bawaan'
                      and c.kind in ('vokal_e', 'serapan')) as "open_choices!"
           from signs s where s.id = $1"#,
        sign_id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or_else(sign_not_found)?;
    Ok((
        r.project_id,
        r.rule_set_id,
        SignSummary {
            id: r.id,
            position: r.position,
            latin: r.latin,
            aksara: r.aksara,
            kind: r.kind,
            status: r.status,
            status_label: r.status.label(),
            confidence: r.confidence,
            open_choices: r.open_choices,
        },
    ))
}

/// Signs of a project: "perlu cek" and "revisi" first, then by position.
#[utoipa::path(
    get, path = "/api/v1/projects/{id}/signs", tag = "papan",
    params(("id" = Uuid, Path), PageQuery),
    responses((status = 200, body = Paged<SignSummary>), (status = 404, body = ErrorBody)),
    security(("kunci_api" = []))
)]
pub async fn list_signs(
    State(state): State<AppState>,
    caller: Caller,
    Path(id): Path<Uuid>,
    Query(query): Query<PageQuery>,
) -> ApiResult<Json<Paged<SignSummary>>> {
    let page = query.resolve();
    let mut tx = begin_for(&state.pool, &caller).await?;
    let exists = sqlx::query_scalar!(
        r#"select exists (select 1 from projects where id = $1 and archived_at is null) as "e!""#,
        id
    )
    .fetch_one(&mut *tx)
    .await?;
    if !exists {
        return Err(project_not_found());
    }
    let total = sqlx::query_scalar!(r#"select count(*) as "n!" from signs where project_id = $1"#, id)
        .fetch_one(&mut *tx)
        .await?;
    let rows = sqlx::query!(
        r#"select s.id, s.position, s.latin, s.aksara,
                  s.kind as "kind: SignKind", s.status as "status: SignStatus",
                  s.confidence as "confidence: SignConfidence",
                  (select count(*) from sign_choices c
                    where c.sign_id = s.id and c.source = 'bawaan'
                      and c.kind in ('vokal_e', 'serapan')) as "open_choices!"
           from signs s where s.project_id = $1
           order by case s.status when 'perlu_cek' then 0 when 'revisi' then 1
                                  when 'siap' then 2 when 'diajukan' then 3 else 4 end,
                    s.position
           limit $2 offset $3"#,
        id,
        page.limit(),
        page.offset()
    )
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    let items = rows
        .into_iter()
        .map(|r| SignSummary {
            id: r.id,
            position: r.position,
            latin: r.latin,
            aksara: r.aksara,
            kind: r.kind,
            status: r.status,
            status_label: r.status.label(),
            confidence: r.confidence,
            open_choices: r.open_choices,
        })
        .collect();
    Ok(Json(Paged {
        items,
        page: page.page,
        per_page: page.per_page,
        total,
    }))
}

async fn sign_detail(tx: &mut Tx, sign_id: Uuid) -> ApiResult<SignDetail> {
    let (project_id, rule_set_id, sign) = sign_summary(tx, sign_id).await?;
    let rule = sqlx::query!(
        r#"select id, script as "script: Script", version, guideline from rule_sets where id = $1"#,
        rule_set_id
    )
    .fetch_one(&mut **tx)
    .await?;
    let origin_map = sqlx::query_scalar!("select origin_map from signs where id = $1", sign_id)
        .fetch_one(&mut **tx)
        .await?;
    let choices = sqlx::query!(
        r#"select id, kind as "kind: AmbiguityKind", lower(latin_span) as "start!",
                  upper(latin_span) as "end!", chosen, alternatives,
                  source as "source: ChoiceSource"
           from sign_choices where sign_id = $1 order by lower(latin_span), id"#,
        sign_id
    )
    .fetch_all(&mut **tx)
    .await?
    .into_iter()
    .map(|c| ChoiceView {
        id: c.id,
        kind: c.kind,
        latin_span: [c.start, c.end],
        chosen: c.chosen,
        alternatives: c.alternatives,
        source: c.source,
    })
    .collect();
    let findings = sqlx::query!(
        r#"select id, rule_code, severity as "severity: FindingSeverity",
                  lower(aksara_span) as "start!", upper(aksara_span) as "end!", message, fix
           from sign_findings where sign_id = $1 order by lower(aksara_span), id"#,
        sign_id
    )
    .fetch_all(&mut **tx)
    .await?
    .into_iter()
    .map(|f| FindingView {
        id: f.id,
        rule_code: f.rule_code,
        severity: f.severity,
        aksara_span: [f.start, f.end],
        message: f.message,
        fix: f.fix,
    })
    .collect();
    let reviews = sqlx::query!(
        r#"select r.id, r.reviewer_id, u.display_name, r.verdict as "verdict: ReviewVerdict",
                  r.note, r.created_at
           from reviews r join users u on u.id = r.reviewer_id
           where r.sign_id = $1 order by r.created_at desc, r.id desc"#,
        sign_id
    )
    .fetch_all(&mut **tx)
    .await?
    .into_iter()
    .map(|r| ReviewView {
        id: r.id,
        reviewer: Person {
            id: r.reviewer_id,
            display_name: r.display_name,
        },
        verdict: r.verdict,
        note: r.note,
        created_at: r.created_at,
    })
    .collect();
    Ok(SignDetail {
        sign,
        project_id,
        rule_set: RuleSetView {
            id: rule.id,
            script: rule.script,
            version: rule.version,
            guideline: rule.guideline,
        },
        origin_map,
        choices,
        findings,
        reviews,
    })
}

/// One sign with its choices, findings, reviews and rule set.
#[utoipa::path(
    get, path = "/api/v1/signs/{id}", tag = "papan",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = SignDetail), (status = 404, body = ErrorBody)),
    security(("kunci_api" = []))
)]
pub async fn get_sign(
    State(state): State<AppState>,
    caller: Caller,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<SignDetail>> {
    let mut tx = begin_for(&state.pool, &caller).await?;
    let detail = sign_detail(&mut tx, id).await?;
    tx.commit().await?;
    Ok(Json(detail))
}

/// Edit a sign's Latin text or kind, typically after a revision request.
/// New text is written again from scratch: earlier choices are dropped.
#[utoipa::path(
    patch, path = "/api/v1/signs/{id}", tag = "papan",
    params(("id" = Uuid, Path)),
    request_body = UpdateSign,
    responses(
        (status = 200, body = SignDetail),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody),
        (status = 422, body = ErrorBody),
    ),
    security(("kunci_api" = []))
)]
pub async fn update_sign(
    State(state): State<AppState>,
    caller: Caller,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateSign>,
) -> ApiResult<Json<SignDetail>> {
    caller.require_writer()?;
    let latin = match body.latin.as_deref().map(str::trim) {
        Some(l) if l.is_empty() || l.chars().count() > LATIN_MAX => {
            return Err(ApiError::unprocessable(
                "nama_papan_tidak_valid",
                format!("Nama papan wajib diisi, paling panjang {LATIN_MAX} karakter."),
            ));
        }
        other => other.map(str::to_owned),
    };
    let mut tx = begin_for(&state.pool, &caller).await?;
    let (sign, project) = lock_editable_sign(&mut tx, id).await?;
    if let Some(kind) = body.kind {
        sqlx::query!("update signs set kind = $2 where id = $1", id, kind as SignKind)
            .execute(&mut *tx)
            .await?;
    }
    if let Some(latin) = latin.filter(|l| *l != sign.latin) {
        let out = engine::transliterate(project.script, &latin, &[]).map_err(|e| engine_error(&e))?;
        let info = engine::rule_info(project.script).map_err(|e| engine_error(&e))?;
        let rule_set = ensure_rule_set(&mut tx, &info).await?;
        let glossary_aksara = sqlx::query_scalar!(
            "select aksara from glossary_terms where script = $1 and lower(latin) = lower($2)",
            project.script as Script,
            latin
        )
        .fetch_optional(&mut *tx)
        .await?;
        let source = if glossary_aksara.is_some() {
            ChoiceSource::Glosarium
        } else {
            ChoiceSource::Bawaan
        };
        sqlx::query!(
            "update signs set latin = $2, aksara = $3, origin_map = $4, confidence = $5,
                              rule_set_id = $6
             where id = $1",
            id,
            latin,
            glossary_aksara.as_deref().unwrap_or(&out.aksara),
            serde_json::to_value(&out.origin_map).map_err(|_| ApiError::internal())?,
            out.confidence as SignConfidence,
            rule_set.id
        )
        .execute(&mut *tx)
        .await?;
        sqlx::query!("delete from sign_choices where sign_id = $1", id)
            .execute(&mut *tx)
            .await?;
        sqlx::query!("delete from sign_findings where sign_id = $1", id)
            .execute(&mut *tx)
            .await?;
        for choice in &out.choices {
            insert_choice(&mut tx, &caller, id, choice, source).await?;
        }
        insert_findings(&mut tx, &caller, id, &out.findings).await?;
        let marks: Vec<_> = out.choices.iter().map(|c| (c.kind, source)).collect();
        settle_status(&mut tx, &caller, id, sign.status, &marks, &out.findings).await?;
    }
    let detail = sign_detail(&mut tx, id).await?;
    tx.commit().await?;
    Ok(Json(detail))
}

/// Moves an edited sign to "siap" or "perlu cek" and records the change.
async fn settle_status(
    tx: &mut Tx,
    caller: &Caller,
    id: Uuid,
    from: SignStatus,
    marks: &[(AmbiguityKind, ChoiceSource)],
    findings: &[EngineFinding],
) -> ApiResult<()> {
    let (action, reason) = if is_resolved(marks, findings) {
        (SignAction::Resolve, "Semua pilihan sudah diputuskan")
    } else {
        (SignAction::LeaveOpen, "Masih ada pilihan yang perlu diputuskan")
    };
    let to = next_sign_status(from, action).map_err(|_| ApiError::internal())?;
    record_sign_status(tx, caller, id, Some(from), to, reason).await
}

/// Locks a sign that a writer may still change: draft project, open status.
async fn lock_editable_sign(tx: &mut Tx, id: Uuid) -> ApiResult<(LockedSign, LockedProject)> {
    let (sign, project) = lock_sign(tx, id).await?;
    if project.status != ProjectStatus::Draft {
        return Err(ApiError::conflict(
            "proyek_bukan_draf",
            "Papan hanya bisa diubah saat proyek berstatus Draf.",
        ));
    }
    if !sign.status.is_editable() {
        return Err(ApiError::conflict(
            "papan_terkunci",
            format!("Papan berstatus \"{}\" tidak bisa diubah.", sign.status.label()),
        ));
    }
    Ok((sign, project))
}

struct LockedSign {
    status: SignStatus,
    latin: String,
}

async fn lock_sign(tx: &mut Tx, id: Uuid) -> ApiResult<(LockedSign, LockedProject)> {
    let project_id = sqlx::query_scalar!("select project_id from signs where id = $1", id)
        .fetch_optional(&mut **tx)
        .await?
        .ok_or_else(sign_not_found)?;
    // Project first, then sign: the same lock order as submit.
    let project = lock_project(tx, project_id).await?;
    let sign = sqlx::query_as!(
        LockedSign,
        r#"select status as "status: SignStatus", latin
           from signs where id = $1 for update"#,
        id
    )
    .fetch_one(&mut **tx)
    .await?;
    Ok((sign, project))
}

/// Decide one ambiguity, e.g. `pepet` or `taling` for a plain "e". The aksara
/// is rewritten with the current rule set and the sign becomes "siap" once
/// nothing is left open.
#[utoipa::path(
    patch, path = "/api/v1/signs/{id}/choices/{choice_id}", tag = "papan",
    params(("id" = Uuid, Path), ("choice_id" = Uuid, Path)),
    request_body = UpdateChoice,
    responses(
        (status = 200, body = SignDetail),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody),
        (status = 422, body = ErrorBody),
    ),
    security(("kunci_api" = []))
)]
pub async fn update_choice(
    State(state): State<AppState>,
    caller: Caller,
    Path((id, choice_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<UpdateChoice>,
) -> ApiResult<Json<SignDetail>> {
    caller.require_writer()?;
    let mut tx = begin_for(&state.pool, &caller).await?;
    let (sign, project) = lock_editable_sign(&mut tx, id).await?;
    let alternatives = sqlx::query_scalar!(
        "select alternatives from sign_choices where id = $1 and sign_id = $2",
        choice_id,
        id
    )
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| {
        ApiError::not_found(
            "pilihan_tidak_ditemukan",
            "Pilihan ini tidak ada pada papan tersebut.",
        )
    })?;
    let chosen = body.chosen.trim().to_lowercase();
    if !alternatives.contains(&chosen) {
        return Err(ApiError::unprocessable(
            "pilihan_tidak_valid",
            format!("Pilihan harus salah satu dari: {}.", alternatives.join(", ")),
        ));
    }
    sqlx::query!(
        "update sign_choices set chosen = $2, source = 'pengguna' where id = $1",
        choice_id,
        chosen
    )
    .execute(&mut *tx)
    .await?;

    let stored = sqlx::query!(
        r#"select kind as "kind: AmbiguityKind", lower(latin_span) as "start!", chosen,
                  source as "source: ChoiceSource"
           from sign_choices where sign_id = $1"#,
        id
    )
    .fetch_all(&mut *tx)
    .await?;
    let decisions: Vec<Decision> = stored
        .iter()
        .filter_map(|c| {
            usize::try_from(c.start).ok().map(|at| Decision {
                kind: c.kind,
                at,
                chosen: c.chosen.clone(),
            })
        })
        .collect();
    let out: EngineOutput =
        engine::transliterate(project.script, &sign.latin, &decisions).map_err(|e| engine_error(&e))?;
    let info = engine::rule_info(project.script).map_err(|e| engine_error(&e))?;
    let rule_set = ensure_rule_set(&mut tx, &info).await?;
    sqlx::query!(
        "update signs set aksara = $2, origin_map = $3, confidence = $4, rule_set_id = $5
         where id = $1",
        id,
        out.aksara,
        serde_json::to_value(&out.origin_map).map_err(|_| ApiError::internal())?,
        out.confidence as SignConfidence,
        rule_set.id
    )
    .execute(&mut *tx)
    .await?;
    sqlx::query!("delete from sign_findings where sign_id = $1", id)
        .execute(&mut *tx)
        .await?;
    insert_findings(&mut tx, &caller, id, &out.findings).await?;

    let marks: Vec<_> = stored.iter().map(|c| (c.kind, c.source)).collect();
    settle_status(&mut tx, &caller, id, sign.status, &marks, &out.findings).await?;
    let detail = sign_detail(&mut tx, id).await?;
    tx.commit().await?;
    Ok(Json(detail))
}

/// Approve a submitted sign, or ask for a revision with a note. When the
/// last sign is reviewed the project becomes approved, or returns to draft
/// if any sign needs revision.
#[utoipa::path(
    post, path = "/api/v1/signs/{id}/review", tag = "tinjauan",
    params(("id" = Uuid, Path)),
    request_body = ReviewRequest,
    responses(
        (status = 200, body = ReviewOutcome),
        (status = 403, body = ErrorBody),
        (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody),
        (status = 422, body = ErrorBody),
    ),
    security(("kunci_api" = []))
)]
pub async fn review_sign(
    State(state): State<AppState>,
    caller: Caller,
    Path(id): Path<Uuid>,
    Json(body): Json<ReviewRequest>,
) -> ApiResult<Json<ReviewOutcome>> {
    caller.require_reviewer()?;
    let note = body.note.map(|n| n.trim().to_owned()).filter(|n| !n.is_empty());
    if body.verdict == ReviewVerdict::MintaRevisi && note.is_none() {
        return Err(ApiError::unprocessable(
            "catatan_wajib",
            "Tulis catatan yang menjelaskan apa yang perlu direvisi.",
        ));
    }
    let mut tx = begin_for(&state.pool, &caller).await?;
    let (sign, mut project) = lock_sign(&mut tx, id).await?;
    if project.created_by == caller.user_id {
        return Err(ApiError::forbidden(
            "Peninjau tidak boleh meninjau proyek yang dibuatnya sendiri.",
        ));
    }
    if !matches!(project.status, ProjectStatus::Submitted | ProjectStatus::InReview) {
        return Err(ApiError::conflict(
            "proyek_belum_diajukan",
            format!(
                "Proyek berstatus \"{}\" tidak sedang menunggu tinjauan.",
                project.status.label()
            ),
        ));
    }
    let action = match body.verdict {
        ReviewVerdict::Setujui => SignAction::Approve,
        ReviewVerdict::MintaRevisi => SignAction::RequestChanges,
    };
    let to = next_sign_status(sign.status, action).map_err(|e| {
        ApiError::conflict(
            "status_papan_tidak_sesuai",
            format!(
                "Papan berstatus \"{}\" tidak sedang menunggu tinjauan.",
                e.from.label()
            ),
        )
    })?;
    sqlx::query!(
        "insert into reviews (org_id, sign_id, reviewer_id, verdict, note) values ($1, $2, $3, $4, $5)",
        caller.org_id,
        id,
        caller.user_id,
        body.verdict as ReviewVerdict,
        note
    )
    .execute(&mut *tx)
    .await?;
    let reason = note.as_deref().unwrap_or("Disetujui peninjau");
    record_sign_status(&mut tx, &caller, id, Some(sign.status), to, reason).await?;

    if project.status == ProjectStatus::Submitted {
        move_project(
            &mut tx,
            &caller,
            &mut project,
            ProjectAction::StartReview,
            "Tinjauan dimulai",
        )
        .await?;
    }
    let statuses = sqlx::query_scalar!(
        r#"select status as "status: SignStatus" from signs where project_id = $1"#,
        project.id
    )
    .fetch_all(&mut *tx)
    .await?;
    match project_action_after_review(&statuses) {
        Some(ProjectAction::Approve) => {
            move_project(
                &mut tx,
                &caller,
                &mut project,
                ProjectAction::Approve,
                "Semua papan disetujui",
            )
            .await?;
        }
        Some(ProjectAction::ReturnForRevision) => {
            let count = statuses.iter().filter(|s| **s == SignStatus::Revisi).count();
            let reason = format!("{count} papan perlu revisi");
            move_project(
                &mut tx,
                &caller,
                &mut project,
                ProjectAction::ReturnForRevision,
                &reason,
            )
            .await?;
        }
        _ => {}
    }
    let (_, _, summary) = sign_summary(&mut tx, id).await?;
    tx.commit().await?;
    tracing::info!(sign = %id, verdict = ?body.verdict, "sign reviewed");
    Ok(Json(ReviewOutcome {
        sign: summary,
        project_status: project.status,
        project_status_label: project.status.label(),
    }))
}
