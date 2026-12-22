//! Test database: a fresh database per test on the cluster in `DATABASE_URL`.
//! Without `DATABASE_URL` the database tests are skipped, so CI without
//! PostgreSQL still passes.

#![allow(dead_code)]

use std::future::Future;

use nawala_api::MIGRATOR;
use nawala_api::auth::generate_key;
use nawala_api::seed::InProcess;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{ConnectOptions, Connection, PgConnection, PgPool};
use uuid::Uuid;

pub struct Keys {
    pub org_id: Uuid,
    pub owner: String,
    pub writer: String,
    pub reviewer: String,
    pub writer_name: String,
    pub reviewer_name: String,
}

/// Runs `test` against a new, migrated database, then drops it.
pub async fn with_db<F, Fut>(name: &str, test: F)
where
    F: FnOnce(PgPool) -> Fut,
    Fut: Future<Output = ()>,
{
    let Ok(url) = std::env::var("DATABASE_URL") else {
        eprintln!("skipping {name}: DATABASE_URL is not set (see crates/nawala-api/README.md)");
        return;
    };
    let base: PgConnectOptions = url.parse().expect("DATABASE_URL parses");
    let db = format!("nawala_test_{}", Uuid::now_v7().simple());
    let mut admin = PgConnection::connect_with(&base.clone().database("postgres"))
        .await
        .expect("connect to the postgres database");
    sqlx::query(sqlx::AssertSqlSafe(format!("create database {db}")))
        .execute(&mut admin)
        .await
        .expect("create test database");

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect_with(base.clone().database(&db).disable_statement_logging())
        .await
        .expect("connect to the test database");
    MIGRATOR.run(&pool).await.expect("migrations run");

    test(pool.clone()).await;

    pool.close().await;
    let _ = sqlx::query(sqlx::AssertSqlSafe(format!(
        "drop database if exists {db} with (force)"
    )))
    .execute(&mut admin)
    .await;
}

/// One organisation with an owner, a writer (penulis) and a reviewer (peninjau).
pub async fn org(pool: &PgPool, slug: &str) -> Keys {
    let org_id: Uuid = sqlx::query_scalar("insert into orgs (name, slug) values ($1, $2) returning id")
        .bind(format!("Organisasi {slug}"))
        .bind(slug)
        .fetch_one(pool)
        .await
        .unwrap();
    let mut tokens = Vec::new();
    for (role, name) in [
        ("owner", format!("Pemilik {slug}")),
        ("maker", format!("Penulis {slug}")),
        ("reviewer", format!("Peninjau {slug}")),
    ] {
        let user_id: Uuid =
            sqlx::query_scalar("insert into users (email, display_name) values ($1, $2) returning id")
                .bind(format!("{role}@{slug}.test"))
                .bind(&name)
                .fetch_one(pool)
                .await
                .unwrap();
        sqlx::query("insert into members (org_id, user_id, role) values ($1, $2, $3::member_role)")
            .bind(org_id)
            .bind(user_id)
            .bind(role)
            .execute(pool)
            .await
            .unwrap();
        let key = generate_key().unwrap();
        sqlx::query(
            "insert into api_keys (org_id, user_id, prefix, secret_hash, label) values ($1, $2, $3, $4, 'uji')",
        )
        .bind(org_id)
        .bind(user_id)
        .bind(&key.prefix)
        .bind(&key.secret_hash)
        .execute(pool)
        .await
        .unwrap();
        tokens.push(key.token);
    }
    Keys {
        org_id,
        owner: tokens[0].clone(),
        writer: tokens[1].clone(),
        reviewer: tokens[2].clone(),
        writer_name: format!("Penulis {slug}"),
        reviewer_name: format!("Peninjau {slug}"),
    }
}

pub fn api(pool: &PgPool) -> InProcess {
    InProcess::new(pool.clone())
}
