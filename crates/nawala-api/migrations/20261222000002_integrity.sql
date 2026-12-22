-- Integrity rules from docs/ERD.md that a foreign key or CHECK cannot express.
-- Child rows already share their parent's org_id through composite foreign
-- keys, so rule 1 needs no trigger. The API enforces the same rules first and
-- returns an Indonesian message; these triggers are the last line.

-- Rule 2: a sign is "siap" only when no default choice still needs a decision
-- and no finding is an error. Deferred so a sign and its choices can be
-- written in one transaction in any order.
create function check_sign_ready() returns trigger
language plpgsql as $$
declare
  current_status sign_status;
begin
  select status into current_status from signs where id = new.id;
  if current_status = 'siap' and (
    exists (
      select 1 from sign_choices c
      where c.sign_id = new.id and c.source = 'bawaan' and c.kind in ('vokal_e', 'serapan')
    )
    or exists (
      select 1 from sign_findings f
      where f.sign_id = new.id and f.severity = 'salah'
    )
  ) then
    raise exception 'sign % cannot be siap while a choice or finding is open', new.id
      using errcode = 'check_violation', constraint = 'signs_ready_rule';
  end if;
  return null;
end;
$$;

create constraint trigger signs_ready_rule
  after insert or update of status on signs
  deferrable initially deferred
  for each row execute function check_sign_ready();

-- Rule 3: a project is approved only when every sign in it is approved.
create function check_project_approved() returns trigger
language plpgsql as $$
begin
  if new.status = 'approved' and new.status is distinct from old.status and (
    not exists (select 1 from signs s where s.project_id = new.id)
    or exists (select 1 from signs s where s.project_id = new.id and s.status <> 'disetujui')
  ) then
    raise exception 'project % has signs that are not approved', new.id
      using errcode = 'check_violation', constraint = 'projects_approved_rule';
  end if;
  return new;
end;
$$;

create trigger projects_approved_rule
  before update of status on projects
  for each row execute function check_project_approved();

-- Rule 3, second half: only approved projects are exported.
create function check_export_allowed() returns trigger
language plpgsql as $$
begin
  if not exists (
    select 1 from projects p
    where p.id = new.project_id and p.status in ('approved', 'exported')
  ) then
    raise exception 'project % is not approved', new.project_id
      using errcode = 'check_violation', constraint = 'exports_approved_rule';
  end if;
  return new;
end;
$$;

create trigger exports_approved_rule
  before insert on exports
  for each row execute function check_export_allowed();

-- Rule 4: reviewers hold the reviewer or owner role and never review a
-- project they created.
create function check_reviewer() returns trigger
language plpgsql as $$
begin
  if exists (
    select 1 from signs s join projects p on p.id = s.project_id
    where s.id = new.sign_id and p.created_by = new.reviewer_id
  ) then
    raise exception 'reviewer % created this project', new.reviewer_id
      using errcode = 'check_violation', constraint = 'reviews_not_own_rule';
  end if;
  if not exists (
    select 1 from members m
    where m.org_id = new.org_id and m.user_id = new.reviewer_id and m.role in ('reviewer', 'owner')
  ) then
    raise exception 'user % may not review in this organisation', new.reviewer_id
      using errcode = 'check_violation', constraint = 'reviews_role_rule';
  end if;
  return new;
end;
$$;

create trigger reviews_reviewer_rule
  before insert on reviews
  for each row execute function check_reviewer();

-- Rules 5 and 6: events, reviews, rule sets and audit logs are append-only.
create function forbid_change() returns trigger
language plpgsql as $$
begin
  raise exception '% is append-only', tg_table_name
    using errcode = 'restrict_violation';
end;
$$;

create trigger project_events_append_only before update or delete on project_events
  for each row execute function forbid_change();
create trigger sign_events_append_only before update or delete on sign_events
  for each row execute function forbid_change();
create trigger reviews_append_only before update or delete on reviews
  for each row execute function forbid_change();
create trigger rule_sets_append_only before update or delete on rule_sets
  for each row execute function forbid_change();
create trigger audit_logs_append_only before update or delete on audit_logs
  for each row execute function forbid_change();
