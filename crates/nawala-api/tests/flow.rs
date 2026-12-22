//! The Papan flow end to end: create, upload, decide, submit, review, export.

#![allow(clippy::too_many_lines)]

mod common;

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use common::{api, org, with_db};

const CSV: &str = "nama,jenis\nKantor Kembang,kantor\nPasar Baru,usaha\n";

fn sign_with<'a>(list: &'a Value, latin: &str) -> &'a Value {
    list["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["latin"] == latin)
        .unwrap()
}

#[tokio::test]
async fn full_flow_from_csv_to_export() {
    with_db("full_flow_from_csv_to_export", |pool| async move {
        let keys = org(&pool, "alpha").await;
        let api = api(&pool);

        // Create.
        let (status, project) = api
            .json(
                Method::POST,
                "/api/v1/projects",
                &keys.writer,
                &json!({ "name": "Kantor Kembang Alpha, 2 papan" }),
            )
            .await;
        assert_eq!(status, StatusCode::CREATED, "{project}");
        assert_eq!(project["status"], "draft");
        assert_eq!(project["script"], "jawa");
        let pid = project["id"].as_str().unwrap().to_owned();

        // Upload.
        let (status, upload) = api
            .call(
                Method::POST,
                &format!("/api/v1/projects/{pid}/signs"),
                Some(&keys.writer),
                Some(("text/csv", CSV.to_owned())),
            )
            .await;
        assert_eq!(status, StatusCode::CREATED, "{upload}");
        assert_eq!(upload["created"], 2);
        assert_eq!(upload["perlu_cek"], 1);
        assert_eq!(upload["siap"], 1);
        assert_eq!(upload["rule_set"]["version"], nawala_core::VERSION);

        // "Perlu cek" comes first in the list.
        let (_, list) = api
            .call(
                Method::GET,
                &format!("/api/v1/projects/{pid}/signs"),
                Some(&keys.writer),
                None,
            )
            .await;
        assert_eq!(list["per_page"], 5);
        assert_eq!(list["total"], 2);
        assert_eq!(list["items"][0]["latin"], "Kantor Kembang");
        assert_eq!(list["items"][0]["status"], "perlu_cek");
        assert_eq!(list["items"][0]["status_label"], "Perlu cek");

        // Submitting with an open choice is refused.
        let (status, err) = api
            .call(
                Method::POST,
                &format!("/api/v1/projects/{pid}/submit"),
                Some(&keys.writer),
                None,
            )
            .await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(err["kode"], "papan_belum_siap");

        // Resolve the choice.
        let sid = sign_with(&list, "Kantor Kembang")["id"]
            .as_str()
            .unwrap()
            .to_owned();
        let (_, detail) = api
            .call(
                Method::GET,
                &format!("/api/v1/signs/{sid}"),
                Some(&keys.writer),
                None,
            )
            .await;
        let choice = &detail["choices"][0];
        assert_eq!(choice["kind"], "vokal_e");
        assert_eq!(choice["source"], "bawaan");
        let cid = choice["id"].as_str().unwrap();
        let before = detail["aksara"].clone();

        let (status, err) = api
            .json(
                Method::PATCH,
                &format!("/api/v1/signs/{sid}/choices/{cid}"),
                &keys.writer,
                &json!({ "chosen": "ulu" }),
            )
            .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(err["kode"], "pilihan_tidak_valid");

        let (status, detail) = api
            .json(
                Method::PATCH,
                &format!("/api/v1/signs/{sid}/choices/{cid}"),
                &keys.writer,
                &json!({ "chosen": "taling" }),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{detail}");
        assert_eq!(detail["status"], "siap");
        assert_eq!(detail["choices"][0]["source"], "pengguna");
        assert_ne!(detail["aksara"], before);

        // Review before submission is refused.
        let (status, err) = api
            .json(
                Method::POST,
                &format!("/api/v1/signs/{sid}/review"),
                &keys.reviewer,
                &json!({ "verdict": "setujui" }),
            )
            .await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(err["kode"], "proyek_belum_diajukan");

        // Export before approval is refused.
        let (status, err) = api
            .call(
                Method::POST,
                &format!("/api/v1/projects/{pid}/exports"),
                Some(&keys.writer),
                None,
            )
            .await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(err["kode"], "proyek_belum_disetujui");

        // Submit.
        let (status, submitted) = api
            .call(
                Method::POST,
                &format!("/api/v1/projects/{pid}/submit"),
                Some(&keys.writer),
                None,
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{submitted}");
        assert_eq!(submitted["status"], "submitted");

        // A writer cannot review.
        let (status, err) = api
            .json(
                Method::POST,
                &format!("/api/v1/signs/{sid}/review"),
                &keys.writer,
                &json!({ "verdict": "setujui" }),
            )
            .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(err["kode"], "akses_ditolak");

        // Approve both.
        let mut final_outcome = Value::Null;
        for s in list["items"].as_array().unwrap() {
            let (status, outcome) = api
                .json(
                    Method::POST,
                    &format!("/api/v1/signs/{}/review", s["id"].as_str().unwrap()),
                    &keys.reviewer,
                    &json!({ "verdict": "setujui" }),
                )
                .await;
            assert_eq!(status, StatusCode::OK, "{outcome}");
            assert_eq!(outcome["sign"]["status"], "disetujui");
            final_outcome = outcome;
        }
        assert_eq!(final_outcome["project_status"], "approved");

        // Export.
        let (status, doc) = api
            .call(
                Method::POST,
                &format!("/api/v1/projects/{pid}/exports?format=json"),
                Some(&keys.writer),
                None,
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{doc}");
        assert_eq!(doc["signs"].as_array().unwrap().len(), 2);
        assert_eq!(doc["signs"][0]["latin"], "Kantor Kembang");
        assert_eq!(doc["signs"][0]["approved_by"], keys.reviewer_name.as_str());
        assert_eq!(doc["signs"][0]["rule_version"], nawala_core::VERSION);
        assert_eq!(doc["organisation"], "Organisasi alpha");

        let svg = doc["signs"][0]["svg"].as_str().unwrap();
        assert!(svg.contains("<svg"), "{svg}");
        assert!(svg.contains("Kantor Kembang"));

        // The same preview, one sign at a time.
        let (status, preview) = api
            .call(
                Method::GET,
                &format!("/api/v1/projects/{pid}/signs/{sid}/svg"),
                Some(&keys.reviewer),
                None,
            )
            .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(preview.as_str().unwrap(), svg);

        // Formats without a renderer say so.
        let (status, err) = api
            .call(
                Method::POST,
                &format!("/api/v1/projects/{pid}/exports?format=pdf"),
                Some(&keys.writer),
                None,
            )
            .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(err["kode"], "format_belum_tersedia");

        // History: every project status change has one event.
        let (_, events) = api
            .call(
                Method::GET,
                &format!("/api/v1/projects/{pid}/events"),
                Some(&keys.writer),
                None,
            )
            .await;
        let path: Vec<&str> = events
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["to_status"].as_str().unwrap())
            .collect();
        assert_eq!(path, ["draft", "submitted", "in_review", "approved", "exported"]);

        // Sign events: upload (2), resolve (1), submit (2), approve (2).
        let sign_events: i64 = sqlx::query_scalar("select count(*) from sign_events")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(sign_events, 7);
        let exports: i64 = sqlx::query_scalar("select count(*) from exports")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(exports, 1);
    })
    .await;
}

#[tokio::test]
async fn revision_returns_the_project_to_draft() {
    with_db("revision_returns_the_project_to_draft", |pool| async move {
        let keys = org(&pool, "beta").await;
        let api = api(&pool);
        let (_, project) = api
            .json(
                Method::POST,
                "/api/v1/projects",
                &keys.writer,
                &json!({ "name": "Revisi" }),
            )
            .await;
        let pid = project["id"].as_str().unwrap().to_owned();
        api.call(
            Method::POST,
            &format!("/api/v1/projects/{pid}/signs"),
            Some(&keys.writer),
            Some((
                "text/csv",
                "nama,jenis\nPasar Baru,usaha\nTaman Kota,fasilitas\n".into(),
            )),
        )
        .await;
        api.call(
            Method::POST,
            &format!("/api/v1/projects/{pid}/submit"),
            Some(&keys.writer),
            None,
        )
        .await;
        let (_, list) = api
            .call(
                Method::GET,
                &format!("/api/v1/projects/{pid}/signs"),
                Some(&keys.writer),
                None,
            )
            .await;
        let pasar = sign_with(&list, "Pasar Baru")["id"].as_str().unwrap().to_owned();
        let taman = sign_with(&list, "Taman Kota")["id"].as_str().unwrap().to_owned();

        // A revision needs a note.
        let (status, err) = api
            .json(
                Method::POST,
                &format!("/api/v1/signs/{pasar}/review"),
                &keys.reviewer,
                &json!({ "verdict": "minta_revisi" }),
            )
            .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(err["kode"], "catatan_wajib");

        let (_, outcome) = api
            .json(
                Method::POST,
                &format!("/api/v1/signs/{pasar}/review"),
                &keys.reviewer,
                &json!({ "verdict": "minta_revisi", "note": "Gunakan nama Pasar Rakyat." }),
            )
            .await;
        assert_eq!(outcome["project_status"], "in_review");
        let (_, outcome) = api
            .json(
                Method::POST,
                &format!("/api/v1/signs/{taman}/review"),
                &keys.reviewer,
                &json!({ "verdict": "setujui" }),
            )
            .await;
        assert_eq!(outcome["project_status"], "draft");

        // Approved signs are locked; the revised one is edited.
        let (status, _) = api
            .json(
                Method::PATCH,
                &format!("/api/v1/signs/{taman}"),
                &keys.writer,
                &json!({ "latin": "Taman Raya" }),
            )
            .await;
        assert_eq!(status, StatusCode::CONFLICT);
        let (status, edited) = api
            .json(
                Method::PATCH,
                &format!("/api/v1/signs/{pasar}"),
                &keys.writer,
                &json!({ "latin": "Pasar Rakyat" }),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{edited}");
        assert_eq!(edited["status"], "siap");
        assert_eq!(edited["reviews"][0]["verdict"], "minta_revisi");

        // Resubmit: only the edited sign goes back to review.
        api.call(
            Method::POST,
            &format!("/api/v1/projects/{pid}/submit"),
            Some(&keys.writer),
            None,
        )
        .await;
        let (_, outcome) = api
            .json(
                Method::POST,
                &format!("/api/v1/signs/{pasar}/review"),
                &keys.reviewer,
                &json!({ "verdict": "setujui" }),
            )
            .await;
        assert_eq!(outcome["project_status"], "approved");
    })
    .await;
}

#[tokio::test]
async fn owner_cannot_review_own_project_and_errors_share_one_shape() {
    with_db("owner_cannot_review_own_project", |pool| async move {
        let keys = org(&pool, "gamma").await;
        let api = api(&pool);

        let (status, err) = api.call(Method::GET, "/api/v1/projects", None, None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert_eq!(err["kode"], "kunci_tidak_valid");
        assert!(err["pesan"].as_str().unwrap().contains("Authorization"));

        // Framework rejections use the same shape.
        let (status, err) = api
            .call(Method::GET, "/api/v1/projects/not-a-uuid", Some(&keys.writer), None)
            .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(err["kode"], "permintaan_tidak_valid");
        let (status, err) = api
            .call(
                Method::POST,
                "/api/v1/projects",
                Some(&keys.writer),
                Some(("application/json", "{\"nama\": 1}".into())),
            )
            .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(err["kode"], "isi_tidak_valid");
        let big = format!("nama,jenis\n{}", "a".repeat(300 * 1024));
        let (status, err) = api
            .call(
                Method::POST,
                "/api/v1/projects/00000000-0000-0000-0000-000000000000/signs",
                Some(&keys.writer),
                Some(("text/csv", big)),
            )
            .await;
        assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
        assert_eq!(err["kode"], "isi_terlalu_besar");
        let (status, err) = api.call(Method::GET, "/api/v1/tidak-ada", None, None).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(err["kode"], "alamat_tidak_ditemukan");

        let bogus = format!("nwl_{}_{}", "a".repeat(8), "b".repeat(32));
        let (status, _) = api.call(Method::GET, "/api/v1/projects", Some(&bogus), None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);

        let (status, err) = api
            .json(Method::POST, "/api/v1/projects", &keys.reviewer, &json!({ "name": "X" }))
            .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(err["kode"], "akses_ditolak");

        let (_, project) = api
            .json(Method::POST, "/api/v1/projects", &keys.owner, &json!({ "name": "Milik pemilik" }))
            .await;
        let pid = project["id"].as_str().unwrap().to_owned();
        let (status, err) = api
            .call(
                Method::POST,
                &format!("/api/v1/projects/{pid}/signs"),
                Some(&keys.owner),
                Some(("text/csv", "nama,jenis\nPasar Baru,toko\n".into())),
            )
            .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(err["kode"], "csv_tidak_valid");
        assert!(err["pesan"].as_str().unwrap().contains("baris 2"));

        api.call(
            Method::POST,
            &format!("/api/v1/projects/{pid}/signs"),
            Some(&keys.owner),
            Some(("text/csv", "nama,jenis\nPasar Baru,usaha\n".into())),
        )
        .await;
        api.call(
            Method::POST,
            &format!("/api/v1/projects/{pid}/submit"),
            Some(&keys.owner),
            None,
        )
        .await;
        let (_, list) = api
            .call(
                Method::GET,
                &format!("/api/v1/projects/{pid}/signs"),
                Some(&keys.owner),
                None,
            )
            .await;
        let sid = list["items"][0]["id"].as_str().unwrap();
        let (status, err) = api
            .json(
                Method::POST,
                &format!("/api/v1/signs/{sid}/review"),
                &keys.owner,
                &json!({ "verdict": "setujui" }),
            )
            .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert!(err["pesan"].as_str().unwrap().contains("sendiri"));

        // The database refuses it too (ERD rule 4).
        let owner_id: uuid::Uuid =
            sqlx::query_scalar("select created_by from projects where id = $1::uuid")
                .bind(&pid)
                .fetch_one(&pool)
                .await
                .unwrap();
        let refused = sqlx::query(
            "insert into reviews (org_id, sign_id, reviewer_id, verdict) values ($1, $2::uuid, $3, 'setujui')",
        )
        .bind(keys.org_id)
        .bind(sid)
        .bind(owner_id)
        .execute(&pool)
        .await;
        assert!(refused.is_err());

        // Default page size is 5.
        for n in 0..6 {
            api.json(
                Method::POST,
                "/api/v1/projects",
                &keys.writer,
                &json!({ "name": format!("Proyek {n}") }),
            )
            .await;
        }
        let (_, page) = api.call(Method::GET, "/api/v1/projects", Some(&keys.writer), None).await;
        assert_eq!(page["items"].as_array().unwrap().len(), 5);
        assert_eq!(page["total"], 7);
        let (_, page2) = api
            .call(Method::GET, "/api/v1/projects?page=2", Some(&keys.writer), None)
            .await;
        assert_eq!(page2["items"].as_array().unwrap().len(), 2);
    })
    .await;
}

#[tokio::test]
async fn seed_builds_the_demo_project() {
    with_db("seed_builds_the_demo_project", |pool| async move {
        let report = nawala_api::seed::run(&pool).await.unwrap();
        assert_eq!(report.keys.len(), 3);
        let counts: Vec<(String, i64)> =
            sqlx::query_as("select status::text, count(*) from signs group by status order by status")
                .fetch_all(&pool)
                .await
                .unwrap();
        let get = |s: &str| counts.iter().find(|(k, _)| k == s).map_or(0, |(_, n)| *n);
        assert_eq!(get("disetujui"), 8);
        assert_eq!(get("revisi"), 2);
        assert_eq!(get("siap"), 1);
        assert_eq!(get("perlu_cek"), 1);
        assert!(matches!(
            nawala_api::seed::run(&pool).await,
            Err(nawala_api::seed::SeedError::AlreadySeeded)
        ));
    })
    .await;
}

#[tokio::test]
async fn every_script_and_checker_findings_are_stored() {
    with_db("every_script_and_checker_findings_are_stored", |pool| async move {
        let keys = org(&pool, "delta").await;
        let api = api(&pool);

        for script in ["sunda", "bali"] {
            let (status, project) = api
                .json(
                    Method::POST,
                    "/api/v1/projects",
                    &keys.writer,
                    &json!({ "name": format!("Papan {script}"), "script": script }),
                )
                .await;
            assert_eq!(status, StatusCode::CREATED);
            assert_eq!(project["script"], script);
            let pid = project["id"].as_str().unwrap();
            let (status, upload) = api
                .call(
                    Method::POST,
                    &format!("/api/v1/projects/{pid}/signs"),
                    Some(&keys.writer),
                    Some(("text/csv", "nama,jenis\nPura Desa,fasilitas\n".into())),
                )
                .await;
            assert_eq!(status, StatusCode::CREATED, "{upload}");
            assert_eq!(upload["rule_set"]["script"], script);
        }

        // A glossary entry typed in the wrong storage order: the checker
        // flags it and the sign cannot be "siap".
        sqlx::query(
            "insert into glossary_terms (org_id, script, latin, aksara) values ($1, 'jawa', 'Kali Bening', $2)",
        )
        .bind(keys.org_id)
        .bind("\u{A9BA}\u{A98F}")
        .execute(&pool)
        .await
        .unwrap();
        let (_, project) = api
            .json(Method::POST, "/api/v1/projects", &keys.writer, &json!({ "name": "Glosarium" }))
            .await;
        let pid = project["id"].as_str().unwrap().to_owned();
        let (_, upload) = api
            .call(
                Method::POST,
                &format!("/api/v1/projects/{pid}/signs"),
                Some(&keys.writer),
                Some(("text/csv", "nama,jenis\nKali Bening,jalan\n".into())),
            )
            .await;
        assert_eq!(upload["perlu_cek"], 1);
        let (_, list) = api
            .call(Method::GET, &format!("/api/v1/projects/{pid}/signs"), Some(&keys.writer), None)
            .await;
        let sid = list["items"][0]["id"].as_str().unwrap();
        let (_, detail) = api
            .call(Method::GET, &format!("/api/v1/signs/{sid}"), Some(&keys.writer), None)
            .await;
        assert_eq!(detail["status"], "perlu_cek");
        let finding = &detail["findings"][0];
        assert!(finding["rule_code"].as_str().unwrap().starts_with("JW-"), "{detail}");
        assert_eq!(finding["severity"], "salah");
        assert_eq!(detail["choices"][0]["source"], "glosarium");
    })
    .await;
}
