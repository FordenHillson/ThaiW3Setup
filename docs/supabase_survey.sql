-- ThaiW3Setup — Anonymous Survey Schema & RPCs for Supabase (PostgreSQL)
-- Run this entire script once in the Supabase Dashboard -> SQL Editor.
-- Re-running is safe (idempotent).

create extension if not exists pgcrypto with schema extensions;

-- 1. Survey configuration (controls remote open/close without app update)
create table if not exists public.surveys (
  id text primary key,
  is_open boolean not null default true,
  created_at timestamptz not null default now()
);

insert into public.surveys (id, is_open)
values ('dlc-songs-of-the-past', true)
on conflict (id) do nothing;

-- 2. One vote per anonymous device_hash per survey (UPSERT lets users change their choice)
create table if not exists public.survey_votes (
  survey_id text not null references public.surveys(id) on delete cascade,
  device_hash text not null,
  choice text not null check (choice in ('community_manual', 'ai_day1')),
  app_version text not null default '',
  os text not null default '',
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  primary key (survey_id, device_hash)
);

-- 3. Anti-spam rate limit log (stores one-way hashed IP + device_hash only)
create table if not exists public.survey_rate_events (
  id bigint generated always as identity primary key,
  ip_hash text not null,
  device_hash text not null,
  created_at timestamptz not null default now()
);

create index if not exists idx_survey_rate_events_ip_time
  on public.survey_rate_events (ip_hash, created_at desc);

create index if not exists idx_survey_rate_events_device_time
  on public.survey_rate_events (device_hash, created_at desc);

-- Lock down direct table access: clients can ONLY interact via the RPC functions below.
alter table public.surveys enable row level security;
alter table public.survey_votes enable row level security;
alter table public.survey_rate_events enable row level security;

revoke all on public.surveys, public.survey_votes, public.survey_rate_events from anon, authenticated;

-- 4. RPC: get_survey_state(survey_id, device_hash)
-- Returns counts ONLY if this device has already voted OR the survey is closed.
create or replace function public.get_survey_state(
  p_survey_id text,
  p_device_hash text
)
returns jsonb
language plpgsql
security definer
set search_path = public, extensions
as $$
declare
  v_is_open boolean;
  v_my_choice text;
  v_community bigint := 0;
  v_ai bigint := 0;
  v_total bigint := 0;
  v_counts jsonb := null;
begin
  if p_device_hash is null or p_device_hash !~ '^[a-f0-9]{64}$' then
    raise exception 'INVALID_DEVICE' using errcode = 'P0001';
  end if;

  select s.is_open
    into v_is_open
  from public.surveys s
  where s.id = p_survey_id;

  if not found then
    return jsonb_build_object(
      'survey_id', p_survey_id,
      'is_open', false,
      'my_choice', null,
      'counts', null
    );
  end if;

  select v.choice
    into v_my_choice
  from public.survey_votes v
  where v.survey_id = p_survey_id
    and v.device_hash = p_device_hash;

  if v_my_choice is not null or not v_is_open then
    select
      count(*) filter (where v.choice = 'community_manual'),
      count(*) filter (where v.choice = 'ai_day1'),
      count(*)
      into v_community, v_ai, v_total
    from public.survey_votes v
    where v.survey_id = p_survey_id;

    v_counts := jsonb_build_object(
      'community_manual', coalesce(v_community, 0),
      'ai_day1', coalesce(v_ai, 0),
      'total', coalesce(v_total, 0)
    );
  end if;

  return jsonb_build_object(
    'survey_id', p_survey_id,
    'is_open', v_is_open,
    'my_choice', v_my_choice,
    'counts', v_counts
  );
end;
$$;

-- 5. RPC: submit_survey_vote(survey_id, device_hash, choice, app_version, os)
-- Enforces open status + anti-spam limits, upserts the vote, and returns updated counts.
create or replace function public.submit_survey_vote(
  p_survey_id text,
  p_device_hash text,
  p_choice text,
  p_app_version text default '',
  p_os text default ''
)
returns jsonb
language plpgsql
security definer
set search_path = public, extensions
as $$
declare
  v_is_open boolean;
  v_headers jsonb := '{}'::jsonb;
  v_raw_headers text;
  v_ip text := 'unknown';
  v_ip_hash text;
  v_existing_vote boolean := false;
  v_ip_burst_count bigint := 0;
  v_device_hour_count bigint := 0;
  v_ip_distinct_new_devices bigint := 0;
  v_community bigint := 0;
  v_ai bigint := 0;
  v_total bigint := 0;
begin
  if p_device_hash is null or p_device_hash !~ '^[a-f0-9]{64}$' then
    raise exception 'INVALID_DEVICE' using errcode = 'P0001';
  end if;

  if p_choice not in ('community_manual', 'ai_day1') then
    raise exception 'INVALID_CHOICE' using errcode = 'P0001';
  end if;

  select s.is_open
    into v_is_open
  from public.surveys s
  where s.id = p_survey_id;

  if not found or not v_is_open then
    raise exception 'SURVEY_CLOSED' using errcode = 'P0001';
  end if;

  -- Extract client IP from PostgREST headers (fall back gracefully outside HTTP context)
  begin
    v_raw_headers := nullif(current_setting('request.headers', true), '');
    if v_raw_headers is not null then
      v_headers := v_raw_headers::jsonb;
    end if;
  exception when others then
    v_headers := '{}'::jsonb;
  end;

  v_ip := coalesce(
    nullif(trim(v_headers->>'cf-connecting-ip'), ''),
    nullif(trim(split_part(coalesce(v_headers->>'x-forwarded-for', ''), ',', 1)), ''),
    'unknown'
  );
  v_ip_hash := encode(extensions.digest(convert_to(v_ip || ':thaiw3-rate-v1', 'utf8'), 'sha256'), 'hex');

  -- Per-device cooldown: max 10 updates/hour per device
  select count(*)
    into v_device_hour_count
  from public.survey_rate_events e
  where e.device_hash = p_device_hash
    and e.created_at >= now() - interval '1 hour';

  if v_device_hour_count >= 10 then
    raise exception 'RATE_LIMITED' using errcode = 'P0001';
  end if;

  -- IP-level burst & new-device-flood protection (when IP header is available)
  if v_ip <> 'unknown' then
    select count(*)
      into v_ip_burst_count
    from public.survey_rate_events e
    where e.ip_hash = v_ip_hash
      and e.created_at >= now() - interval '1 minute';

    if v_ip_burst_count >= 10 then
      raise exception 'RATE_LIMITED' using errcode = 'P0001';
    end if;

    select exists(
      select 1
      from public.survey_votes v
      where v.survey_id = p_survey_id
        and v.device_hash = p_device_hash
    ) into v_existing_vote;

    if not v_existing_vote then
      select count(distinct e.device_hash)
        into v_ip_distinct_new_devices
      from public.survey_rate_events e
      where e.ip_hash = v_ip_hash
        and e.device_hash <> p_device_hash
        and e.created_at >= now() - interval '24 hours';

      if v_ip_distinct_new_devices >= 15 then
        raise exception 'RATE_LIMITED' using errcode = 'P0001';
      end if;
    end if;
  end if;

  -- Prune expired rate events for this IP and record current attempt
  delete from public.survey_rate_events e
  where e.ip_hash = v_ip_hash
    and e.created_at < now() - interval '24 hours';

  insert into public.survey_rate_events (ip_hash, device_hash)
  values (v_ip_hash, p_device_hash);

  insert into public.survey_votes (survey_id, device_hash, choice, app_version, os)
  values (
    p_survey_id,
    p_device_hash,
    p_choice,
    left(coalesce(p_app_version, ''), 64),
    left(coalesce(p_os, ''), 32)
  )
  on conflict (survey_id, device_hash) do update
    set choice = excluded.choice,
        app_version = excluded.app_version,
        os = excluded.os,
        updated_at = now();

  select
    count(*) filter (where v.choice = 'community_manual'),
    count(*) filter (where v.choice = 'ai_day1'),
    count(*)
    into v_community, v_ai, v_total
  from public.survey_votes v
  where v.survey_id = p_survey_id;

  return jsonb_build_object(
    'survey_id', p_survey_id,
    'is_open', true,
    'my_choice', p_choice,
    'counts', jsonb_build_object(
      'community_manual', coalesce(v_community, 0),
      'ai_day1', coalesce(v_ai, 0),
      'total', coalesce(v_total, 0)
    )
  );
end;
$$;

revoke all on function public.get_survey_state(text, text) from public;
revoke all on function public.submit_survey_vote(text, text, text, text, text) from public;
grant execute on function public.get_survey_state(text, text) to anon, authenticated;
grant execute on function public.submit_survey_vote(text, text, text, text, text) to anon, authenticated;

-- 6. Admin summary view (for Supabase Dashboard only — NOT granted to anon/authenticated)
create or replace view public.survey_summary as
select
  s.id as survey_id,
  s.is_open,
  count(v.device_hash) as total_votes,
  count(*) filter (where v.choice = 'community_manual') as community_manual_votes,
  count(*) filter (where v.choice = 'ai_day1') as ai_day1_votes,
  round(
    100.0 * count(*) filter (where v.choice = 'community_manual') / nullif(count(v.device_hash), 0),
    2
  ) as community_manual_pct,
  round(
    100.0 * count(*) filter (where v.choice = 'ai_day1') / nullif(count(v.device_hash), 0),
    2
  ) as ai_day1_pct,
  max(v.updated_at) as last_vote_at
from public.surveys s
left join public.survey_votes v on v.survey_id = s.id
group by s.id, s.is_open;

revoke all on public.survey_summary from anon, authenticated;
