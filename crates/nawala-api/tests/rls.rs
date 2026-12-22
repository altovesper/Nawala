//! Row-Level Security: one organisation never sees or writes another's rows.

#![allow(clippy::too_many_lines)]

mod common;

use axum::http::{Method, StatusCode};
use nawala_api::db::begin_for_org;
use serde_json::json;
use uuid::Uuid;

use common::{api, org, with_db};

#[tokio::test]
async fn org_b_cannot_read_or_write_org_a() {
    with_db("org_b_cannot_read_or_write_org_a", |pool| async move {
        let a = org(&pool, "org-a").await;
        let b = org(&pool, "org-b").await;
        let api = api(&pool);

        let (_, project) = api
            .json(
                Method::POST,
                "/api/v1/projects",
                &a.writer,
                &json!({ "name": "Rahasia A" }),
            )
            .await;
        let pid = project["id"].as_str().unwrap().to_owned();
        api.call(
            Method::POST,
            &format!("/api/v1/projects/{pid}/signs"),
            Some(&a.writer),
            Some(("text/csv", "nama,jenis\nKantor Kembang,kantor\n".into())),
        )
        .await;

        // Through the API: B gets 404s and an empty list.
        let (status, err) = api
            .call(Method::GET, &format!("/api/v1/projects/{pid}"), Some(&b.writer), None)
            .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(err["kode"], "proyek_tidak_ditemukan");
        let (_, list) = api.call(Method::GET, "/api/v1/projects", Some(&b.writer), None).await;
        assert_eq!(list["total"], 0);
        let (status, _) = api
            .call(Method::GET, &format!("/api/v1/projects/{pid}/signs"), Some(&b.writer), None)
            .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        let (status, _) = api
            .call(Method::POST, &format!("/api/v1/projects/{pid}/submit"), Some(&b.writer), None)
            .await;
        assert_eq!(status, StatusCode::NOT_FOUND);

        let (_, a_signs) = api
            .call(Method::GET, &format!("/api/v1/projects/{pid}/signs"), Some(&a.writer), None)
            .await;
        let a_sign = a_signs["items"][0]["id"].as_str().unwrap();
        let (status, _) = api
            .call(
                Method::GET,
                &format!("/api/v1/projects/{pid}/signs/{a_sign}/svg"),
                Some(&b.writer),
                None,
            )
            .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        let (status, _) = api
            .call(Method::GET, &format!("/api/v1/signs/{a_sign}"), Some(&b.reviewer), None)
            .await;
        assert_eq!(status, StatusCode::NOT_FOUND);

        // Directly in SQL, under B's context: no rows from A in any table.
        let mut tx = begin_for_org(&pool, b.org_id).await.unwrap();
        for table in [
            "projects",
            "signs",
            "sign_choices",
            "sign_events",
            "project_events",
            "orgs",
            "members",
            "api_keys",
        ] {
            let leaked: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
                "select count(*) from {table} where {} = $1",
                if table == "orgs" { "id" } else { "org_id" }
            )))
            .bind(a.org_id)
            .fetch_one(&mut *tx)
            .await
            .unwrap();
            assert_eq!(leaked, 0, "{table} leaks org A rows to org B");
        }
        let users_seen: i64 = sqlx::query_scalar(
            "select count(*) from users where display_name like '%org-a'",
        )
        .fetch_one(&mut *tx)
        .await
        .unwrap();
        assert_eq!(users_seen, 0);

        // Writing a row for A from B's context is refused by the policy.
        let a_project: Uuid = pid.parse().unwrap();
        let actor: Uuid = sqlx::query_scalar("select user_id from members limit 1")
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        let write = sqlx::query(
            "insert into project_events (org_id, project_id, actor_id, to_status) values ($1, $2, $3, 'draft')",
        )
        .bind(a.org_id)
        .bind(a_project)
        .bind(actor)
        .execute(&mut *tx)
        .await;
        let err = write.unwrap_err();
        let code = err.as_database_error().and_then(sqlx::error::DatabaseError::code).unwrap();
        assert_eq!(code, "42501", "expected an RLS violation, got {err}");
        tx.rollback().await.unwrap();

        // A still sees its own rows under its own context.
        let mut tx = begin_for_org(&pool, a.org_id).await.unwrap();
        let own: i64 = sqlx::query_scalar("select count(*) from signs")
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        assert_eq!(own, 1);
        tx.rollback().await.unwrap();

        // With no org set, nothing is visible at all.
        let mut tx = pool.begin().await.unwrap();
        sqlx::query("set local role nawala_app")
            .execute(&mut *tx)
            .await
            .unwrap();
        let none: i64 = sqlx::query_scalar("select count(*) from projects")
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        assert_eq!(none, 0);
        tx.rollback().await.unwrap();
    })
    .await;
}

#[tokio::test]
async fn events_are_append_only_and_export_needs_approval() {
    with_db("events_are_append_only", |pool| async move {
        let a = org(&pool, "append").await;
        let api = api(&pool);
        let (_, project) = api
            .json(Method::POST, "/api/v1/projects", &a.writer, &json!({ "name": "Riwayat" }))
            .await;
        let pid: Uuid = project["id"].as_str().unwrap().parse().unwrap();

        let update = sqlx::query("update project_events set reason = 'ubah'")
            .execute(&pool)
            .await;
        assert!(update.is_err(), "events must not be updated");
        let delete = sqlx::query("delete from project_events").execute(&pool).await;
        assert!(delete.is_err(), "events must not be deleted");

        let creator: Uuid = sqlx::query_scalar("select created_by from projects where id = $1")
            .bind(pid)
            .fetch_one(&pool)
            .await
            .unwrap();
        let export = sqlx::query(
            "insert into exports (org_id, project_id, format, sign_count, created_by) values ($1, $2, 'json', 0, $3)",
        )
        .bind(a.org_id)
        .bind(pid)
        .bind(creator)
        .execute(&pool)
        .await;
        assert!(export.is_err(), "a draft project must not be exported");

        let approve = sqlx::query("update projects set status = 'approved' where id = $1")
            .bind(pid)
            .execute(&pool)
            .await;
        assert!(approve.is_err(), "a project without approved signs must not be approved");
    })
    .await;
}
