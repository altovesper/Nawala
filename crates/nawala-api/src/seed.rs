//! Deterministic demo data: one fictional organisation and one project whose
//! signs are in mixed states.
//!
//! Organisation, users and keys are inserted directly; everything after that
//! goes through the HTTP API in-process, so the seed follows exactly the same
//! rules and leaves the same event history as real use.

use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::{Uuid, uuid};

use crate::auth::generate_key;
use crate::config::Config;
use crate::error::ApiError;
use crate::models::MemberRole;

pub const ORG_ID: Uuid = uuid!("0193f2a0-0000-7000-8000-000000000001");
pub const ORG_NAME: &str = "Dinas Contoh Kota Sentosa";
pub const ORG_SLUG: &str = "dinas-contoh-kota-sentosa";
pub const PROJECT_NAME: &str = "Kantor Kecamatan Sentosa, 12 papan";

/// Fictional people. `.test` is a reserved domain, so no address is real.
pub const USERS: [(Uuid, &str, &str, MemberRole); 3] = [
    (
        uuid!("0193f2a0-0000-7000-8000-000000000101"),
        "Bayu Nugroho",
        "bayu@sentosa.test",
        MemberRole::Owner,
    ),
    (
        uuid!("0193f2a0-0000-7000-8000-000000000102"),
        "Raka Pradipta",
        "raka@sentosa.test",
        MemberRole::Maker,
    ),
    (
        uuid!("0193f2a0-0000-7000-8000-000000000103"),
        "Sekar Wulandari",
        "sekar@sentosa.test",
        MemberRole::Reviewer,
    ),
];

/// The signs, in upload order.
pub const SIGNS_CSV: &str = "nama,jenis
Kantor Kecamatan Sentosa,kantor
Balai Desa Sentosa,kantor
Pusat Kesehatan Masyarakat,fasilitas
Jalan Merdeka,jalan
Jalan Melati,jalan
Perpustakaan Kecamatan,fasilitas
Pasar Sentosa Baru,usaha
Kantor Urusan Agama,kantor
Sekolah Dasar Negeri 2 Sentosa,fasilitas
Taman Bacaan Warga,fasilitas
Gedung Serbaguna,fasilitas
Toko Roti Lestari,usaha
";

/// How each plain "e" is pronounced, word by word.
const E_SPELLING: &[(&str, &[&str])] = &[
    ("kecamatan", &["pepet"]),
    ("sentosa", &["pepet"]),
    ("desa", &["taling"]),
    ("kesehatan", &["pepet", "taling"]),
    ("masyarakat", &[]),
    ("merdeka", &["pepet", "taling"]),
    ("melati", &["pepet"]),
    ("perpustakaan", &["pepet"]),
    ("sekolah", &["pepet"]),
    ("negeri", &["pepet", "pepet"]),
    ("gedung", &["pepet"]),
    ("serbaguna", &["pepet"]),
    ("lestari", &["pepet"]),
];

/// Signs the reviewer returns, with the note.
const REVISIONS: &[(&str, &str)] = &[
    (
        "Jalan Merdeka",
        "Periksa ulang e kedua pada Merdeka: dibaca taling.",
    ),
    (
        "Sekolah Dasar Negeri 2 Sentosa",
        "Ikuti nama resmi sekolah: SD Negeri 2 Sentosa.",
    ),
    (
        "Gedung Serbaguna",
        "Pastikan nama gedung sesuai surat keputusan camat.",
    ),
    (
        "Toko Roti Lestari",
        "Papan usaha ditulis sesuai izin usaha; minta salinannya.",
    ),
];

#[derive(Debug)]
pub struct SeededKey {
    pub display_name: &'static str,
    pub role: MemberRole,
    pub token: String,
}

#[derive(Debug)]
pub struct SeedReport {
    pub org_id: Uuid,
    pub project_id: Uuid,
    pub keys: Vec<SeededKey>,
}

#[derive(Debug, thiserror::Error)]
pub enum SeedError {
    #[error("the database already holds the demo organisation; reset it first")]
    AlreadySeeded,
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    #[error("{0}")]
    Api(String),
}

impl From<ApiError> for SeedError {
    fn from(err: ApiError) -> Self {
        Self::Api(format!("{}: {}", err.kode, err.pesan))
    }
}

/// Calls the router in-process. Used by the seed and the integration tests.
#[derive(Debug, Clone)]
pub struct InProcess {
    pub app: Router,
}

impl InProcess {
    /// # Panics
    /// Never: the default bind address is a valid literal.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        let config = Config {
            database_url: String::new(),
            bind: Config::DEFAULT_BIND.parse().expect("default bind address"),
            cors_origin: None,
            body_limit: Config::DEFAULT_BODY_LIMIT,
        };
        Self {
            app: crate::app(pool, &config),
        }
    }

    /// Sends one request and returns the status and the JSON body (`Null`
    /// when the body is empty).
    ///
    /// # Panics
    /// When the request cannot be built, which only happens on a bad URI.
    pub async fn call(
        &self,
        method: Method,
        uri: &str,
        key: Option<&str>,
        body: Option<(&str, String)>,
    ) -> (StatusCode, Value) {
        let mut req = Request::builder().method(method).uri(uri);
        if let Some(key) = key {
            req = req.header(header::AUTHORIZATION, format!("Bearer {key}"));
        }
        let req = match body {
            Some((content_type, body)) => req
                .header(header::CONTENT_TYPE, content_type)
                .body(Body::from(body)),
            None => req.body(Body::empty()),
        }
        .expect("valid request");
        let res = self.app.clone().oneshot(req).await.expect("router is infallible");
        let status = res.status();
        let bytes = res
            .into_body()
            .collect()
            .await
            .map_or_else(|_| axum::body::Bytes::new(), http_body_util::Collected::to_bytes);
        let value = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes)
                .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned()))
        };
        (status, value)
    }

    /// Sends JSON.
    pub async fn json(&self, method: Method, uri: &str, key: &str, body: &Value) -> (StatusCode, Value) {
        self.call(
            method,
            uri,
            Some(key),
            Some(("application/json", body.to_string())),
        )
        .await
    }
}

fn expect_ok(step: &str, (status, body): (StatusCode, Value)) -> Result<Value, SeedError> {
    if status.is_success() {
        Ok(body)
    } else {
        Err(SeedError::Api(format!("{step}: {status} {body}")))
    }
}

fn as_str<'a>(value: &'a Value, field: &str) -> Result<&'a str, SeedError> {
    value[field]
        .as_str()
        .ok_or_else(|| SeedError::Api(format!("response has no {field}")))
}

/// Decision for the plain "e" at `start` in `latin`, from [`E_SPELLING`].
#[must_use]
pub fn spelling_for(latin: &str, start: usize) -> Option<&'static str> {
    let mut offset = 0;
    for word in latin.split(' ') {
        let end = offset + word.len();
        if (offset..end).contains(&start) {
            let lower = word.to_lowercase();
            let nth = word[..start - offset]
                .bytes()
                .filter(|b| b.eq_ignore_ascii_case(&b'e'))
                .count();
            return E_SPELLING
                .iter()
                .find(|(w, _)| *w == lower)
                .and_then(|(_, list)| list.get(nth).copied());
        }
        offset = end + 1;
    }
    None
}

async fn insert_people(pool: &PgPool) -> Result<Vec<SeededKey>, SeedError> {
    let mut tx = pool.begin().await?;
    let exists = sqlx::query_scalar!(
        r#"select exists (select 1 from orgs where id = $1 or slug = $2) as "e!""#,
        ORG_ID,
        ORG_SLUG
    )
    .fetch_one(&mut *tx)
    .await?;
    if exists {
        return Err(SeedError::AlreadySeeded);
    }
    sqlx::query!(
        "insert into orgs (id, name, slug, default_script) values ($1, $2, $3, 'jawa')",
        ORG_ID,
        ORG_NAME,
        ORG_SLUG
    )
    .execute(&mut *tx)
    .await?;
    let mut keys = Vec::new();
    for (id, name, email, role) in USERS {
        sqlx::query!(
            "insert into users (id, email, display_name) values ($1, $2, $3)
             on conflict (id) do nothing",
            id,
            email,
            name
        )
        .execute(&mut *tx)
        .await?;
        sqlx::query!(
            "insert into members (org_id, user_id, role) values ($1, $2, $3)",
            ORG_ID,
            id,
            role as MemberRole
        )
        .execute(&mut *tx)
        .await?;
        let key = generate_key()?;
        sqlx::query!(
            "insert into api_keys (org_id, user_id, prefix, secret_hash, label)
             values ($1, $2, $3, $4, $5)",
            ORG_ID,
            id,
            key.prefix,
            key.secret_hash,
            format!("Kunci demo {name}")
        )
        .execute(&mut *tx)
        .await?;
        sqlx::query!(
            "insert into audit_logs (org_id, actor_id, action, detail)
             values ($1, $2, 'api_key.create', $3)",
            ORG_ID,
            USERS[0].0,
            json!({ "user_id": id, "prefix": key.prefix })
        )
        .execute(&mut *tx)
        .await?;
        keys.push(SeededKey {
            display_name: name,
            role,
            token: key.token,
        });
    }
    // An approved spelling: glossary entries win over the engine's default.
    let glossary = crate::engine::transliterate(crate::models::Script::Jawa, "Balai Desa Sentosa", &[])
        .map_err(|e| SeedError::Api(e.to_string()))?;
    let decisions: Vec<_> = glossary
        .choices
        .iter()
        .filter_map(|c| {
            spelling_for("Balai Desa Sentosa", c.latin.start).map(|s| crate::engine::Decision {
                kind: c.kind,
                at: c.latin.start,
                chosen: s.to_owned(),
            })
        })
        .collect();
    let approved =
        crate::engine::transliterate(crate::models::Script::Jawa, "Balai Desa Sentosa", &decisions)
            .map_err(|e| SeedError::Api(e.to_string()))?;
    sqlx::query!(
        "insert into glossary_terms (org_id, script, latin, aksara, note, approved_by)
         values ($1, 'jawa', 'Balai Desa Sentosa', $2, $3, $4)",
        ORG_ID,
        approved.aksara,
        "Desa dibaca taling, Sentosa dibaca pepet.",
        USERS[2].0
    )
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(keys)
}

/// Seeds the database. Refuses to run twice.
///
/// Reads as the story it tells, so it is kept in one piece.
///
/// # Errors
/// When the demo organisation already exists or a step fails.
#[allow(clippy::too_many_lines)]
pub async fn run(pool: &PgPool) -> Result<SeedReport, SeedError> {
    let keys = insert_people(pool).await?;
    let writer = keys[1].token.clone();
    let reviewer = keys[2].token.clone();
    let api = InProcess::new(pool.clone());

    let project = expect_ok(
        "create project",
        api.json(
            Method::POST,
            "/api/v1/projects",
            &writer,
            &json!({ "name": PROJECT_NAME, "client_name": "Kecamatan Sentosa", "script": "jawa" }),
        )
        .await,
    )?;
    let project_id = as_str(&project, "id")?.to_owned();
    let pid: Uuid = project_id
        .parse()
        .map_err(|_| SeedError::Api("bad project id".into()))?;
    expect_ok(
        "upload csv",
        api.call(
            Method::POST,
            &format!("/api/v1/projects/{project_id}/signs"),
            Some(&writer),
            Some(("text/csv", SIGNS_CSV.to_owned())),
        )
        .await,
    )?;

    let ids = sign_ids(&api, &writer, &project_id).await?;
    for (latin, id) in &ids {
        resolve_choices(&api, &writer, latin, id).await?;
    }
    expect_ok(
        "submit",
        api.call(
            Method::POST,
            &format!("/api/v1/projects/{project_id}/submit"),
            Some(&writer),
            None,
        )
        .await,
    )?;
    for (latin, id) in &ids {
        let review = match REVISIONS.iter().find(|(name, _)| name == latin) {
            Some((_, note)) => json!({ "verdict": "minta_revisi", "note": note }),
            None => json!({ "verdict": "setujui" }),
        };
        expect_ok(
            "review",
            api.json(
                Method::POST,
                &format!("/api/v1/signs/{id}/review"),
                &reviewer,
                &review,
            )
            .await,
        )?;
    }

    // The writer starts on the revisions: one is fixed, one is renamed and
    // waits for a decision, two are untouched.
    let merdeka = &ids
        .iter()
        .find(|(l, _)| l == "Jalan Merdeka")
        .ok_or_else(|| SeedError::Api("missing sign".into()))?
        .1;
    resolve_choices(&api, &writer, "Jalan Merdeka", merdeka).await?;
    let school = &ids
        .iter()
        .find(|(l, _)| l == "Sekolah Dasar Negeri 2 Sentosa")
        .ok_or_else(|| SeedError::Api("missing sign".into()))?
        .1;
    expect_ok(
        "rename sign",
        api.json(
            Method::PATCH,
            &format!("/api/v1/signs/{school}"),
            &writer,
            &json!({ "latin": "SD Negeri 2 Sentosa" }),
        )
        .await,
    )?;

    Ok(SeedReport {
        org_id: ORG_ID,
        project_id: pid,
        keys,
    })
}

async fn sign_ids(api: &InProcess, key: &str, project_id: &str) -> Result<Vec<(String, String)>, SeedError> {
    let mut out = Vec::new();
    for page in 1.. {
        let body = expect_ok(
            "list signs",
            api.call(
                Method::GET,
                &format!("/api/v1/projects/{project_id}/signs?page={page}&per_page=50"),
                Some(key),
                None,
            )
            .await,
        )?;
        let items = body["items"].as_array().cloned().unwrap_or_default();
        if items.is_empty() {
            break;
        }
        for item in items {
            out.push((
                as_str(&item, "latin")?.to_owned(),
                as_str(&item, "id")?.to_owned(),
            ));
        }
    }
    // Upload order, so reviews follow the list on paper.
    let order: Vec<&str> = SIGNS_CSV
        .lines()
        .skip(1)
        .map(|l| l.split(',').next().unwrap_or(""))
        .collect();
    out.sort_by_key(|(latin, _)| order.iter().position(|o| o == latin));
    Ok(out)
}

/// Decides every choice of a sign from [`E_SPELLING`].
async fn resolve_choices(api: &InProcess, key: &str, latin: &str, sign_id: &str) -> Result<(), SeedError> {
    let detail = expect_ok(
        "sign detail",
        api.call(Method::GET, &format!("/api/v1/signs/{sign_id}"), Some(key), None)
            .await,
    )?;
    for choice in detail["choices"].as_array().cloned().unwrap_or_default() {
        let start = choice["latin_span"][0]
            .as_u64()
            .and_then(|n| usize::try_from(n).ok())
            .unwrap_or(usize::MAX);
        let Some(chosen) = spelling_for(latin, start) else {
            continue;
        };
        let choice_id = as_str(&choice, "id")?;
        expect_ok(
            "decide choice",
            api.json(
                Method::PATCH,
                &format!("/api/v1/signs/{sign_id}/choices/{choice_id}"),
                key,
                &json!({ "chosen": chosen }),
            )
            .await,
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spelling_lookup_counts_es_per_word() {
        let latin = "Pusat Kesehatan Masyarakat";
        let first = latin.find("Ke").unwrap() + 1;
        let second = latin.find("se").unwrap() + 1;
        assert_eq!(spelling_for(latin, first), Some("pepet"));
        assert_eq!(spelling_for(latin, second), Some("taling"));
        assert_eq!(spelling_for("Jalan Baru", 1), None);
    }

    #[test]
    fn csv_has_twelve_signs_and_revisions_exist() {
        let names: Vec<_> = SIGNS_CSV.lines().skip(1).collect();
        assert_eq!(names.len(), 12);
        for (name, _) in REVISIONS {
            assert!(names.iter().any(|l| l.starts_with(name)), "{name}");
        }
    }
}
