# nawala-api: Papan

Backend of Papan, the signboard app in Nawala. An organisation creates a project, uploads a CSV of names, and Nawala writes each name in aksara Jawa, Sunda or Bali. The checker runs on every result. A language reviewer approves each sign or asks for a revision with a note, and approved projects are exported with an SVG preview of each sign.

Stack: axum 0.8, tokio, sqlx 0.9 (PostgreSQL, queries checked at compile time), utoipa (OpenAPI 3.1) with Scalar, Argon2id API keys, tracing.

## Run it locally

You need PostgreSQL 18 or newer. The schema uses the built-in `uuidv7()`, so it runs on 18 and 19 without changes. `scripts/dev-db.sh` creates a throwaway cluster with trust auth on localhost, port 54329:

```sh
export PGBIN="/c/Program Files/PostgreSQL/18/bin"   # only if initdb is not on PATH
scripts/dev-db.sh start                              # prints the DATABASE_URL
export DATABASE_URL=postgres://nawala@localhost:54329/nawala

cargo run -p nawala-api -- migrate                   # apply migrations
cargo run -p nawala-api -- seed                      # demo data, prints three API keys once
cargo run -p nawala-api                              # serve on 127.0.0.1:8080
scripts/dev-db.sh stop
```

Settings come from the environment (see `.env.example`): `DATABASE_URL`, `NAWALA_BIND`, `NAWALA_CORS_ORIGIN` (the one allowed browser origin; none when empty) and `NAWALA_BODY_LIMIT` (bytes, 256 KiB by default).

Interactive docs: `http://127.0.0.1:8080/docs`.

The seed adds a fictional organisation, "Dinas Contoh Kota Sentosa", with three members: Bayu Nugroho (owner), Raka Pradipta (writer, `maker`) and Sekar Wulandari (reviewer). It also adds the project "Kantor Kecamatan Sentosa, 12 papan". The seed drives the real API, so the project carries a true history: uploaded, decided, submitted, reviewed (8 approved, 4 returned) and partly revised. It ends up in draft with signs in four states: 8 `disetujui`, 2 `revisi`, 1 `siap` and 1 `perlu_cek`.

## Tests

```sh
cargo test -p nawala-api
```

Unit tests cover the state machines, the engine adapter, key handling and config. The integration tests in `tests/` run the full flow (create, upload, decide, submit, review, revise, export) and prove that organisation B cannot read or write organisation A's rows. Each test creates its own database on the cluster in `DATABASE_URL` and drops it afterwards. When `DATABASE_URL` is unset they print a skip notice and pass, so CI without PostgreSQL stays green.

The repo includes `.sqlx/`, so the crate builds without a database. After changing a query, run `cargo sqlx prepare -- --all-targets` in this directory against a migrated database.

## Endpoints

All endpoints except `health` need `Authorization: Bearer nwl_<prefix>_<secret>`. Errors always look like `{ "kode": "proyek_tidak_ditemukan", "pesan": "..." }` with a matching HTTP status. Lists return 5 items per page by default (`?page=`, `?per_page=` up to 50).

| Method | Path | Who | What |
|---|---|---|---|
| GET | `/api/v1/health` | anyone | Liveness and core version |
| POST | `/api/v1/projects` | writer | Create a draft project (`name`, `client_name`, `script`) |
| GET | `/api/v1/projects` | member | List projects, newest first |
| GET | `/api/v1/projects/{id}` | member | Detail with sign counts per status |
| PATCH | `/api/v1/projects/{id}` | writer | Rename, change client |
| DELETE | `/api/v1/projects/{id}` | writer | Archive (soft delete) |
| POST | `/api/v1/projects/{id}/signs` | writer | Upload CSV `nama,jenis` (`text/csv`) |
| GET | `/api/v1/projects/{id}/signs` | member | Signs, "perlu cek" and "revisi" first |
| GET | `/api/v1/projects/{id}/signs/{sign_id}/svg` | member | Signboard preview (`image/svg+xml`) |
| POST | `/api/v1/projects/{id}/submit` | writer | Submit for review; every sign must be `siap` |
| GET | `/api/v1/projects/{id}/events` | member | Project status history |
| POST | `/api/v1/projects/{id}/exports?format=json` | member | Export an approved project, SVG per sign |
| GET | `/api/v1/signs/{id}` | member | Sign with choices, findings, reviews and rule set |
| PATCH | `/api/v1/signs/{id}` | writer | Edit Latin text or kind (after a revision request) |
| PATCH | `/api/v1/signs/{id}/choices/{choice_id}` | writer | Decide an ambiguity, e.g. `pepet` or `taling` |
| POST | `/api/v1/signs/{id}/review` | reviewer | `setujui`, or `minta_revisi` with a `note` |

Roles: `owner` may write and review, `maker` writes (penulis), `reviewer` reviews (peninjau). Nobody reviews a project they created.

## How it is built

- **Statuses.** `src/state.rs` holds two pure state machines, sign (`perlu_cek → siap → diajukan → disetujui | revisi`) and project (`draft → submitted → in_review → approved → exported`, with `in_review → draft` when a sign needs revision). Handlers ask them before every change and write the `*_events` row in the same transaction.
- **Row-Level Security.** Each request runs in a transaction as the `nawala_app` role, with `set_config('app.org_id', <org>, true)`. Every org-owned table has a policy on `org_id`. Child tables reach their parent through composite foreign keys on `(org_id, id)`, so a row cannot point across organisations. The API key lookup is the one query that runs before the org is known, so it uses the connection's own role.
- **Integrity in the database too.** Triggers enforce the ERD rules: a sign is `siap` only when nothing is left to decide and no `salah` finding remains, a project is approved only when all its signs are, only approved projects are exported, no one reviews their own project, and events, reviews, rule sets and audit logs are append-only.
- **One adapter for the core.** `src/engine.rs` is the only module that calls `nawala_core` (transliterate, check) and `nawala_render`. Each sign stores its rule set (core version, guideline, SHA-256 of the rule file), so old results can be reproduced.
- **Export.** The handler builds one document with every approved sign, its rule version, its reviewer and its SVG, then hands it to a `Renderer` for the file format. JSON is built in. PDF or a ZIP of SVGs can be added as another renderer.

## Departures from `docs/ERD.md`

- `api_keys.user_id`: a key acts for one member, so reviews and events always have an actor and a role.
- `signs.confidence` (`pasti` / `perlu_cek`): the engine's verdict, kept apart from the review status.
- `projects.archived_at`: the column that ERD rule 10 asks for.
- `export_format` gains `json`, and `exports.storage_key` is null for inline exports.
- Rule 1 uses composite foreign keys instead of triggers. The guarantee is the same, and it is declarative.
- Checker findings from the core are stored as `salah`. `saran` stays free for advisory rules.

## Not done yet

- PDF and SVG-ZIP exports; only `json` has a renderer.
- Endpoints for organisations, members, API keys and the glossary. The seed and the database cover them, but there is no HTTP surface yet.
- In production, the login role needs membership in `nawala_app`. The migration grants it to the role that runs migrations.
