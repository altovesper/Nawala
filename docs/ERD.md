# ERD Nawala

Model data aplikasi Papan (`crates/nawala-api`), dengan Postgres 19: kunci UUID v7, `created_at` di setiap tabel, status sebagai enum dengan tabel `*_events`, dan Row-Level Security per organisasi. Mesin inti tidak menyimpan apa pun; hanya aplikasi Papan yang memakai basis data.

```mermaid
erDiagram
  orgs ||--o{ members : "punya"
  users ||--o{ members : "bergabung"
  orgs ||--o{ api_keys : "menerbitkan"
  orgs ||--o{ projects : "memiliki"
  orgs ||--o{ glossary_terms : "menetapkan"
  rule_sets ||--o{ signs : "dipakai oleh"
  projects ||--o{ signs : "berisi"
  projects ||--o{ project_events : "riwayat"
  signs ||--o{ sign_choices : "pilihan ambiguitas"
  signs ||--o{ sign_findings : "temuan pemeriksa"
  signs ||--o{ reviews : "ditinjau"
  signs ||--o{ sign_events : "riwayat"
  projects ||--o{ exports : "diekspor"
  users ||--o{ reviews : "menulis"
  orgs ||--o{ audit_logs : "mencatat"

  orgs {
    uuid id PK
    text name
    text slug UK
    script default_script
    timestamptz created_at
    timestamptz updated_at
    timestamptz archived_at
  }
  users {
    uuid id PK
    citext email UK
    text display_name
    timestamptz created_at
    timestamptz updated_at
  }
  members {
    uuid id PK
    uuid org_id FK
    uuid user_id FK
    member_role role "owner|maker|reviewer"
    timestamptz created_at
  }
  api_keys {
    uuid id PK
    uuid org_id FK
    text prefix UK
    text secret_hash "Argon2id"
    text label
    timestamptz last_used_at
    timestamptz revoked_at
    timestamptz created_at
  }
  rule_sets {
    uuid id PK
    script script "jawa|sunda|bali"
    text version "semver, sama dengan berkas TOML"
    text guideline "pedoman acuan"
    text checksum "sha256 berkas aturan"
    timestamptz created_at
  }
  glossary_terms {
    uuid id PK
    uuid org_id FK
    script script
    text latin
    text aksara "ejaan yang disetujui"
    text note
    uuid approved_by FK
    timestamptz created_at
    timestamptz updated_at
  }
  projects {
    uuid id PK
    uuid org_id FK
    text name
    text client_name
    script script
    project_status status "draft|submitted|in_review|approved|exported"
    uuid created_by FK
    timestamptz created_at
    timestamptz updated_at
  }
  signs {
    uuid id PK
    uuid org_id FK
    uuid project_id FK
    int position
    text latin
    text aksara
    sign_kind kind "kantor|usaha|jalan|fasilitas"
    sign_status status "perlu_cek|siap|diajukan|disetujui|revisi"
    uuid rule_set_id FK
    jsonb origin_map
    timestamptz created_at
    timestamptz updated_at
  }
  sign_choices {
    uuid id PK
    uuid org_id FK
    uuid sign_id FK
    ambiguity_kind kind "vokal_e|murda|rekan|gugus|serapan"
    int4range latin_span
    text chosen
    text[] alternatives
    choice_source source "bawaan|pengguna|glosarium"
    timestamptz created_at
  }
  sign_findings {
    uuid id PK
    uuid org_id FK
    uuid sign_id FK
    text rule_code "mis. BL-NFC-01"
    finding_severity severity "salah|saran"
    int4range aksara_span
    text message
    text fix
    timestamptz created_at
  }
  reviews {
    uuid id PK
    uuid org_id FK
    uuid sign_id FK
    uuid reviewer_id FK
    review_verdict verdict "setujui|minta_revisi"
    text note
    timestamptz created_at
  }
  project_events {
    uuid id PK
    uuid org_id FK
    uuid project_id FK
    uuid actor_id FK
    project_status from_status
    project_status to_status
    text reason
    timestamptz created_at
  }
  sign_events {
    uuid id PK
    uuid org_id FK
    uuid sign_id FK
    uuid actor_id FK
    sign_status from_status
    sign_status to_status
    text reason
    timestamptz created_at
  }
  exports {
    uuid id PK
    uuid org_id FK
    uuid project_id FK
    export_format format "pdf|svg_zip|csv"
    text storage_key
    int sign_count
    uuid created_by FK
    timestamptz created_at
  }
  audit_logs {
    uuid id PK
    uuid org_id FK
    uuid actor_id FK
    text action
    jsonb detail
    timestamptz created_at
  }
```

## Aturan integritas

1. Semua `id` adalah UUID v7. Tabel milik organisasi punya `org_id` dan dilindungi RLS lewat `SET LOCAL app.org_id`. Tabel anak menyalin `org_id` induknya dan diperiksa dengan pemicu, supaya tidak ada baris lintas organisasi.
2. `signs.status` hanya boleh `siap` bila tidak ada `sign_choices` bersumber `bawaan` dengan jenis yang mewajibkan keputusan (`vokal_e`, `serapan`) dan tidak ada `sign_findings` bertingkat `salah`.
3. `projects.status` hanya boleh `approved` bila semua `signs` di dalamnya `disetujui`. Proyek hanya bisa diekspor bila `approved`.
4. Peninjau tidak boleh meninjau papan buatannya sendiri: `reviews.reviewer_id` harus berbeda dari `projects.created_by` (CHECK lewat pemicu). Peran peninjau wajib `reviewer` atau `owner`.
5. Setiap perubahan status menulis satu baris ke `project_events` atau `sign_events`. Baris event tidak pernah diubah atau dihapus.
6. `rule_sets` hanya bisa ditambah, tidak diubah. Papan selalu menunjuk versi aturan yang dipakai saat ditulis, jadi hasil lama bisa direproduksi.
7. `glossary_terms` unik per `(org_id, script, latin)`. Bila istilah ada di glosarium, pilihan glosarium mengalahkan pilihan bawaan dan dicatat dengan `source = glosarium`.
8. Kunci API disimpan sebagai prefix dan hash Argon2id. Rahasianya hanya ditampilkan sekali saat dibuat.
9. Perubahan pengaturan, anggota, kunci, dan glosarium dicatat di `audit_logs`.
10. Proyek dan organisasi dihapus lunak lewat `archived_at`. Tinjauan dan event tidak pernah dihapus.
