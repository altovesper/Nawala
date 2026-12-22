//! One error shape for every response: `{ "kode": ..., "pesan": ... }`.

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use utoipa::ToSchema;

/// Error body. `kode` is stable for clients; `pesan` is for people.
#[derive(Debug, Serialize, ToSchema)]
pub struct ErrorBody {
    #[schema(example = "proyek_tidak_ditemukan")]
    pub kode: &'static str,
    #[schema(example = "Proyek tidak ditemukan atau bukan milik organisasi ini.")]
    pub pesan: String,
}

#[derive(Debug)]
pub struct ApiError {
    pub status: StatusCode,
    pub kode: &'static str,
    pub pesan: String,
}

pub type ApiResult<T> = Result<T, ApiError>;

impl ApiError {
    #[must_use]
    pub fn new(status: StatusCode, kode: &'static str, pesan: impl Into<String>) -> Self {
        Self {
            status,
            kode,
            pesan: pesan.into(),
        }
    }

    #[must_use]
    pub fn bad_request(kode: &'static str, pesan: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, kode, pesan)
    }

    #[must_use]
    pub fn unprocessable(kode: &'static str, pesan: impl Into<String>) -> Self {
        Self::new(StatusCode::UNPROCESSABLE_ENTITY, kode, pesan)
    }

    #[must_use]
    pub fn conflict(kode: &'static str, pesan: impl Into<String>) -> Self {
        Self::new(StatusCode::CONFLICT, kode, pesan)
    }

    #[must_use]
    pub fn not_found(kode: &'static str, pesan: impl Into<String>) -> Self {
        Self::new(StatusCode::NOT_FOUND, kode, pesan)
    }

    #[must_use]
    pub fn forbidden(pesan: impl Into<String>) -> Self {
        Self::new(StatusCode::FORBIDDEN, "akses_ditolak", pesan)
    }

    #[must_use]
    pub fn unauthorized(pesan: impl Into<String>) -> Self {
        Self::new(StatusCode::UNAUTHORIZED, "kunci_tidak_valid", pesan)
    }

    #[must_use]
    pub fn internal() -> Self {
        Self::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "galat_server",
            "Server sedang bermasalah. Coba lagi beberapa saat lagi.",
        )
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = ErrorBody {
            kode: self.kode,
            pesan: self.pesan,
        };
        (self.status, Json(body)).into_response()
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(err: sqlx::Error) -> Self {
        if let sqlx::Error::Database(db) = &err {
            match db.code().as_deref() {
                // check_violation, raised by the integrity triggers too.
                Some("23514") => {
                    tracing::warn!(constraint = ?db.constraint(), "integrity rule refused a write");
                    return Self::conflict(
                        "aturan_data_dilanggar",
                        "Perubahan ini melanggar aturan data Papan dan tidak disimpan.",
                    );
                }
                Some("23505") => {
                    return Self::conflict(
                        "data_ganda",
                        "Data yang sama sudah ada. Periksa kembali isiannya.",
                    );
                }
                Some("42501") => {
                    tracing::warn!("row-level security refused a write");
                    return Self::forbidden("Data ini bukan milik organisasi pemilik kunci.");
                }
                _ => {}
            }
        }
        tracing::error!(error = %err, "database error");
        Self::internal()
    }
}
