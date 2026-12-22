-- Papan schema, translated from docs/ERD.md.
-- Keys are UUID v7 from uuidv7() (built into PostgreSQL 18 and later).

create extension if not exists citext;

create type script as enum ('jawa', 'sunda', 'bali');
create type member_role as enum ('owner', 'maker', 'reviewer');
create type project_status as enum ('draft', 'submitted', 'in_review', 'approved', 'exported');
create type sign_kind as enum ('kantor', 'usaha', 'jalan', 'fasilitas');
create type sign_status as enum ('perlu_cek', 'siap', 'diajukan', 'disetujui', 'revisi');
create type sign_confidence as enum ('pasti', 'perlu_cek');
create type ambiguity_kind as enum ('vokal_e', 'murda', 'rekan', 'gugus', 'serapan');
create type choice_source as enum ('bawaan', 'pengguna', 'glosarium');
create type finding_severity as enum ('salah', 'saran');
create type review_verdict as enum ('setujui', 'minta_revisi');
create type export_format as enum ('pdf', 'svg_zip', 'csv', 'json');

create function set_updated_at() returns trigger
language plpgsql as $$
begin
  new.updated_at := now();
  return new;
end;
$$;

create table orgs (
  id             uuid primary key default uuidv7(),
  name           text not null check (length(trim(name)) > 0),
  slug           text not null unique check (slug ~ '^[a-z0-9]+(-[a-z0-9]+)*$'),
  default_script script not null default 'jawa',
  created_at     timestamptz not null default now(),
  updated_at     timestamptz not null default now(),
  archived_at    timestamptz
);

create table users (
  id           uuid primary key default uuidv7(),
  email        citext not null unique,
  display_name text not null check (length(trim(display_name)) > 0),
  created_at   timestamptz not null default now(),
  updated_at   timestamptz not null default now()
);

create table members (
  id         uuid primary key default uuidv7(),
  org_id     uuid not null references orgs (id),
  user_id    uuid not null references users (id),
  role       member_role not null,
  created_at timestamptz not null default now(),
  unique (org_id, user_id)
);
create index members_user_idx on members (user_id);

-- user_id is not in the ERD diagram: a key acts for one member, so reviews
-- and events always have an actor and a role.
create table api_keys (
  id           uuid primary key default uuidv7(),
  org_id       uuid not null,
  user_id      uuid not null,
  prefix       text not null unique check (prefix ~ '^[a-z0-9]{8}$'),
  secret_hash  text not null check (secret_hash like '$argon2id$%'),
  label        text not null,
  last_used_at timestamptz,
  revoked_at   timestamptz,
  created_at   timestamptz not null default now(),
  foreign key (org_id, user_id) references members (org_id, user_id)
);
create index api_keys_org_idx on api_keys (org_id);

create table rule_sets (
  id         uuid primary key default uuidv7(),
  script     script not null,
  version    text not null check (version ~ '^\d+\.\d+\.\d+'),
  guideline  text not null,
  checksum   text not null check (checksum ~ '^[0-9a-f]{64}$'),
  created_at timestamptz not null default now(),
  unique (script, checksum)
);

create table glossary_terms (
  id          uuid primary key default uuidv7(),
  org_id      uuid not null references orgs (id),
  script      script not null,
  latin       text not null check (length(trim(latin)) > 0),
  aksara      text not null check (length(aksara) > 0),
  note        text,
  approved_by uuid references users (id),
  created_at  timestamptz not null default now(),
  updated_at  timestamptz not null default now(),
  unique (org_id, script, latin)
);

create table projects (
  id          uuid primary key default uuidv7(),
  org_id      uuid not null references orgs (id),
  name        text not null check (length(trim(name)) between 1 and 200),
  client_name text,
  script      script not null,
  status      project_status not null default 'draft',
  created_by  uuid not null references users (id),
  created_at  timestamptz not null default now(),
  updated_at  timestamptz not null default now(),
  archived_at timestamptz,
  unique (org_id, id)
);
create index projects_org_recent_idx on projects (org_id, created_at desc) where archived_at is null;

create table signs (
  id          uuid primary key default uuidv7(),
  org_id      uuid not null,
  project_id  uuid not null,
  position    int not null check (position > 0),
  latin       text not null check (length(trim(latin)) between 1 and 200),
  aksara      text not null,
  kind        sign_kind not null,
  status      sign_status not null,
  -- Not in the ERD diagram: the engine's word, kept so the list can sort
  -- "perlu cek" first without recomputing.
  confidence  sign_confidence not null,
  rule_set_id uuid not null references rule_sets (id),
  origin_map  jsonb not null default '[]',
  created_at  timestamptz not null default now(),
  updated_at  timestamptz not null default now(),
  foreign key (org_id, project_id) references projects (org_id, id),
  unique (project_id, position),
  unique (org_id, id)
);
create index signs_project_status_idx on signs (project_id, status, position);

create table sign_choices (
  id           uuid primary key default uuidv7(),
  org_id       uuid not null,
  sign_id      uuid not null,
  kind         ambiguity_kind not null,
  latin_span   int4range not null check (not isempty(latin_span) and lower(latin_span) >= 0),
  chosen       text not null,
  alternatives text[] not null check (cardinality(alternatives) >= 2),
  source       choice_source not null,
  created_at   timestamptz not null default now(),
  foreign key (org_id, sign_id) references signs (org_id, id),
  check (chosen = any (alternatives))
);
create index sign_choices_sign_idx on sign_choices (sign_id);

create table sign_findings (
  id          uuid primary key default uuidv7(),
  org_id      uuid not null,
  sign_id     uuid not null,
  rule_code   text not null check (rule_code ~ '^(JW|SD|BL)-[A-Z]{3}-\d{2}$'),
  severity    finding_severity not null,
  aksara_span int4range not null,
  message     text not null,
  fix         text,
  created_at  timestamptz not null default now(),
  foreign key (org_id, sign_id) references signs (org_id, id)
);
create index sign_findings_sign_idx on sign_findings (sign_id);

create table reviews (
  id          uuid primary key default uuidv7(),
  org_id      uuid not null,
  sign_id     uuid not null,
  reviewer_id uuid not null references users (id),
  verdict     review_verdict not null,
  note        text,
  created_at  timestamptz not null default now(),
  foreign key (org_id, sign_id) references signs (org_id, id),
  check (verdict = 'setujui' or length(trim(coalesce(note, ''))) > 0)
);
create index reviews_sign_idx on reviews (sign_id, created_at desc);

create table project_events (
  id          uuid primary key default uuidv7(),
  org_id      uuid not null,
  project_id  uuid not null,
  actor_id    uuid not null references users (id),
  from_status project_status,
  to_status   project_status not null,
  reason      text,
  created_at  timestamptz not null default now(),
  foreign key (org_id, project_id) references projects (org_id, id),
  check (from_status is distinct from to_status)
);
create index project_events_project_idx on project_events (project_id, created_at);

create table sign_events (
  id          uuid primary key default uuidv7(),
  org_id      uuid not null,
  sign_id     uuid not null,
  actor_id    uuid not null references users (id),
  from_status sign_status,
  to_status   sign_status not null,
  reason      text,
  created_at  timestamptz not null default now(),
  foreign key (org_id, sign_id) references signs (org_id, id),
  check (from_status is distinct from to_status)
);
create index sign_events_sign_idx on sign_events (sign_id, created_at);

-- storage_key is null when the export is returned inline (JSON).
create table exports (
  id          uuid primary key default uuidv7(),
  org_id      uuid not null,
  project_id  uuid not null,
  format      export_format not null,
  storage_key text,
  sign_count  int not null check (sign_count >= 0),
  created_by  uuid not null references users (id),
  created_at  timestamptz not null default now(),
  foreign key (org_id, project_id) references projects (org_id, id)
);
create index exports_project_idx on exports (project_id, created_at desc);

create table audit_logs (
  id         uuid primary key default uuidv7(),
  org_id     uuid not null references orgs (id),
  actor_id   uuid references users (id),
  action     text not null,
  detail     jsonb not null default '{}',
  created_at timestamptz not null default now()
);
create index audit_logs_org_idx on audit_logs (org_id, created_at desc);

create trigger orgs_updated_at before update on orgs for each row execute function set_updated_at();
create trigger users_updated_at before update on users for each row execute function set_updated_at();
create trigger glossary_terms_updated_at before update on glossary_terms for each row execute function set_updated_at();
create trigger projects_updated_at before update on projects for each row execute function set_updated_at();
create trigger signs_updated_at before update on signs for each row execute function set_updated_at();
