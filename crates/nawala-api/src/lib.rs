//! Papan: signboard projects over the Nawala core.
//!
//! An organisation uploads a CSV of names, the core writes each in aksara, a
//! language reviewer approves or returns each sign, and approved projects are
//! exported. Every status change is checked by [`state`] and recorded in an
//! `*_events` table in the same transaction.

use std::time::Duration;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::http::{HeaderName, HeaderValue, Method, header};
use sqlx::PgPool;
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::trace::TraceLayer;
use utoipa::OpenApi;
use utoipa_scalar::{Scalar, Servable};

pub mod auth;
pub mod config;
pub mod db;
pub mod engine;
pub mod error;
pub mod export;
pub mod models;
pub mod openapi;
pub mod routes;
pub mod seed;
pub mod state;

pub use config::Config;

/// Embedded migrations, shared by the binary and the tests.
pub static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!();

#[derive(Debug, Clone)]
pub struct AppState {
    pub pool: PgPool,
}

/// The full HTTP application.
pub fn app(pool: PgPool, config: &Config) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(match &config.cors_origin {
            Some(origin) => AllowOrigin::exact(origin.clone()),
            None => AllowOrigin::list(Vec::<HeaderValue>::new()),
        })
        .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::DELETE])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE])
        .expose_headers([HeaderName::from_static("x-export-id")])
        .max_age(Duration::from_secs(600));

    Router::new()
        .nest("/api/v1", routes::router())
        .merge(Scalar::with_url("/docs", openapi::ApiDoc::openapi()))
        .layer(axum::middleware::map_response(error::uniform_errors))
        .layer(DefaultBodyLimit::max(config.body_limit))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(AppState { pool })
}
