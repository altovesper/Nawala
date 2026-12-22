//! API keys: `nwl_<prefix>_<secret>`.
//!
//! The prefix is stored in clear to find the row; the secret is stored only
//! as an Argon2id PHC string and is shown once, when the key is created.

use argon2::Argon2;
use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use axum::extract::FromRequestParts;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use sqlx::PgPool;
use uuid::Uuid;

use crate::AppState;
use crate::error::ApiError;
use crate::models::MemberRole;

const KEY_TAG: &str = "nwl";
const PREFIX_LEN: usize = 8;
const SECRET_LEN: usize = 32;
const ALPHABET: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";

/// Who is calling: resolved from the API key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Caller {
    pub org_id: Uuid,
    pub user_id: Uuid,
    pub role: MemberRole,
}

impl Caller {
    /// # Errors
    /// When the caller is not a writer (penulis).
    pub fn require_writer(&self) -> Result<(), ApiError> {
        if self.role.can_write() {
            Ok(())
        } else {
            Err(ApiError::forbidden(
                "Hanya penulis atau pemilik organisasi yang boleh mengubah proyek.",
            ))
        }
    }

    /// # Errors
    /// When the caller is not a reviewer (peninjau).
    pub fn require_reviewer(&self) -> Result<(), ApiError> {
        if self.role.can_review() {
            Ok(())
        } else {
            Err(ApiError::forbidden(
                "Hanya peninjau atau pemilik organisasi yang boleh meninjau papan.",
            ))
        }
    }
}

/// A freshly generated key. `token` is what the client sends.
#[derive(Debug)]
pub struct NewKey {
    pub prefix: String,
    pub token: String,
    pub secret_hash: String,
}

fn random_chars(len: usize) -> Result<String, getrandom::Error> {
    let mut bytes = vec![0u8; len];
    getrandom::fill(&mut bytes)?;
    // 256 is a multiple of neither 36 nor a power of it; the bias is below
    // one bit per key and does not matter at 32 characters.
    Ok(bytes
        .iter()
        .map(|b| char::from(ALPHABET[usize::from(*b) % ALPHABET.len()]))
        .collect())
}

/// Generates a key and its Argon2id hash.
///
/// # Errors
/// When the system random source or the hasher fails.
pub fn generate_key() -> Result<NewKey, ApiError> {
    let prefix = random_chars(PREFIX_LEN).map_err(|_| ApiError::internal())?;
    let secret = random_chars(SECRET_LEN).map_err(|_| ApiError::internal())?;
    let secret_hash = Argon2::default()
        .hash_password(secret.as_bytes())
        .map_err(|_| ApiError::internal())?
        .to_string();
    Ok(NewKey {
        token: format!("{KEY_TAG}_{prefix}_{secret}"),
        prefix,
        secret_hash,
    })
}

/// Splits a token into prefix and secret, or `None` when malformed.
#[must_use]
pub fn split_token(token: &str) -> Option<(&str, &str)> {
    let rest = token.strip_prefix(KEY_TAG)?.strip_prefix('_')?;
    let (prefix, secret) = rest.split_once('_')?;
    let valid = |s: &str, len: usize| s.len() == len && s.bytes().all(|b| ALPHABET.contains(&b));
    (valid(prefix, PREFIX_LEN) && valid(secret, SECRET_LEN)).then_some((prefix, secret))
}

fn verify(secret: &str, hash: &str) -> bool {
    PasswordHash::new(hash).is_ok_and(|parsed| {
        Argon2::default()
            .verify_password(secret.as_bytes(), &parsed)
            .is_ok()
    })
}

/// Looks the key up and checks its secret.
///
/// Runs as the connection's own role: the organisation is not known yet, so
/// this is the one query that RLS cannot scope.
///
/// # Errors
/// When the key is unknown, revoked or wrong, or the database fails.
pub async fn authenticate(pool: &PgPool, token: &str) -> Result<Caller, ApiError> {
    let invalid = || ApiError::unauthorized("Kunci API tidak dikenali atau sudah dicabut.");
    let (prefix, secret) = split_token(token).ok_or_else(invalid)?;
    let row = sqlx::query!(
        r#"select k.id, k.org_id, k.user_id, k.secret_hash, m.role as "role: MemberRole"
           from api_keys k
           join members m on m.org_id = k.org_id and m.user_id = k.user_id
           join orgs o on o.id = k.org_id
           where k.prefix = $1 and k.revoked_at is null and o.archived_at is null"#,
        prefix
    )
    .fetch_optional(pool)
    .await?
    .ok_or_else(invalid)?;

    let secret = secret.to_owned();
    let hash = row.secret_hash;
    // Argon2 is deliberately slow; keep it off the async workers.
    let ok = tokio::task::spawn_blocking(move || verify(&secret, &hash))
        .await
        .map_err(|_| ApiError::internal())?;
    if !ok {
        return Err(invalid());
    }
    sqlx::query!("update api_keys set last_used_at = now() where id = $1", row.id)
        .execute(pool)
        .await?;
    Ok(Caller {
        org_id: row.org_id,
        user_id: row.user_id,
        role: row.role,
    })
}

impl FromRequestParts<AppState> for Caller {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| {
                ApiError::unauthorized("Sertakan kunci API di header Authorization: Bearer <kunci>.")
            })?;
        let token = header
            .strip_prefix("Bearer ")
            .ok_or_else(|| ApiError::unauthorized("Format header harus Authorization: Bearer <kunci>."))?;
        authenticate(&state.pool, token.trim()).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_key_round_trips() {
        let key = generate_key().unwrap();
        let (prefix, secret) = split_token(&key.token).unwrap();
        assert_eq!(prefix, key.prefix);
        assert!(key.secret_hash.starts_with("$argon2id$"));
        assert!(verify(secret, &key.secret_hash));
        assert!(!verify("x".repeat(32).as_str(), &key.secret_hash));
    }

    #[test]
    fn malformed_tokens_are_rejected() {
        assert!(split_token("").is_none());
        assert!(split_token("nwl_abc_def").is_none());
        assert!(split_token(&format!("xyz_{}_{}", "a".repeat(8), "b".repeat(32))).is_none());
        assert!(split_token(&format!("nwl_{}_{}", "A".repeat(8), "b".repeat(32))).is_none());
        assert!(split_token(&format!("nwl_{}_{}", "a".repeat(8), "b".repeat(32))).is_some());
    }
}
