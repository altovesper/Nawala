-- Row-Level Security. The API runs every org-scoped transaction as
-- nawala_app after `select set_config('app.org_id', <org>, true)`, so a row
-- of another organisation is invisible and cannot be written.
-- RLS is enabled, not forced: the table owner (migrations, seeding and the
-- API key lookup that happens before the org is known) is not filtered.

do $$
begin
  if not exists (select from pg_roles where rolname = 'nawala_app') then
    create role nawala_app nologin;
  end if;
end;
$$;

-- The connecting role switches to nawala_app with SET LOCAL ROLE.
grant nawala_app to current_user;

create function app_org_id() returns uuid
language sql stable as $$
  select nullif(current_setting('app.org_id', true), '')::uuid
$$;

grant usage on schema public to nawala_app;
grant execute on function app_org_id() to nawala_app;

grant select on orgs, users, members, api_keys to nawala_app;
grant select, insert on rule_sets to nawala_app;
grant select, insert, update on glossary_terms, projects, signs to nawala_app;
grant select, insert, update, delete on sign_choices to nawala_app;
grant select, insert, delete on sign_findings to nawala_app;
grant select, insert on reviews, project_events, sign_events, exports, audit_logs to nawala_app;

alter table orgs enable row level security;
create policy org_self on orgs using (id = app_org_id());

-- A user is visible when they belong to the current organisation; members is
-- itself filtered, so this follows the same boundary.
alter table users enable row level security;
create policy users_in_org on users
  using (exists (select 1 from members m where m.user_id = users.id));

alter table members enable row level security;
create policy org_isolation on members using (org_id = app_org_id()) with check (org_id = app_org_id());

alter table api_keys enable row level security;
create policy org_isolation on api_keys using (org_id = app_org_id()) with check (org_id = app_org_id());

alter table glossary_terms enable row level security;
create policy org_isolation on glossary_terms using (org_id = app_org_id()) with check (org_id = app_org_id());

alter table projects enable row level security;
create policy org_isolation on projects using (org_id = app_org_id()) with check (org_id = app_org_id());

alter table signs enable row level security;
create policy org_isolation on signs using (org_id = app_org_id()) with check (org_id = app_org_id());

alter table sign_choices enable row level security;
create policy org_isolation on sign_choices using (org_id = app_org_id()) with check (org_id = app_org_id());

alter table sign_findings enable row level security;
create policy org_isolation on sign_findings using (org_id = app_org_id()) with check (org_id = app_org_id());

alter table reviews enable row level security;
create policy org_isolation on reviews using (org_id = app_org_id()) with check (org_id = app_org_id());

alter table project_events enable row level security;
create policy org_isolation on project_events using (org_id = app_org_id()) with check (org_id = app_org_id());

alter table sign_events enable row level security;
create policy org_isolation on sign_events using (org_id = app_org_id()) with check (org_id = app_org_id());

alter table exports enable row level security;
create policy org_isolation on exports using (org_id = app_org_id()) with check (org_id = app_org_id());

alter table audit_logs enable row level security;
create policy org_isolation on audit_logs using (org_id = app_org_id()) with check (org_id = app_org_id());
