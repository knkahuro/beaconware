# Database Schema — Beacon.io

PostgreSQL (Supabase-compatible). Designed for beacon fleet data and high-volume sighting writes.

## Tables

### `beacons`

Registered beacon devices.

```sql
create table beacons (
  id uuid primary key default gen_random_uuid(),
  uuid text not null unique,
  major smallint not null default 0,
  minor smallint not null default 0,
  name text,
  description text,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

create index idx_beacons_uuid on beacons(uuid);
create index idx_beacons_major_minor on beacons(major, minor);
```

### `sightings`

Individual beacon sighting events from gateways/phones. High-write, time-series workload.

```sql
create table sightings (
  id bigint generated always as identity primary key,
  beacon_id uuid not null references beacons(id) on delete cascade,
  gateway_id text not null,
  rssi smallint,
  battery smallint check (battery between 0 and 100),
  humidity smallint check (humidity between 0 and 100),
  temperature real,
  motion_counter integer,
  gateway_lat double precision,
  gateway_lon double precision,
  ts timestamptz not null default now(),
  received_at timestamptz not null default now()
);

create index idx_sightings_beacon_ts on sightings(beacon_id, ts desc);
create index idx_sightings_gateway_ts on sightings(gateway_id, ts desc);
create index idx_sightings_ts on sightings(ts desc);

-- Optional: TimescaleDB hypertable for retention/downsampling
-- select create_hypertable('sightings', 'ts', if_not_exists => true);
```

### `gateways`

Registered gateway / phone devices that forward sightings.

```sql
create table gateways (
  id text primary key,
  name text,
  location_lat double precision,
  location_lon double precision,
  last_seen timestamptz,
  created_at timestamptz not null default now()
);
```

### `api_keys`

Authentication and rate-limit tier per client.

```sql
create table api_keys (
  id uuid primary key default gen_random_uuid(),
  key_hash text not null unique,
  name text not null,
  tier text not null default 'starter',
  read_only boolean not null default false,
  rate_limit_per_min integer not null default 100,
  created_at timestamptz not null default now(),
  last_used_at timestamptz
);
```

### `organizations` (BAAS / multi-tenant)

```sql
create table organizations (
  id uuid primary key default gen_random_uuid(),
  name text not null,
  plan text not null default 'free',
  created_at timestamptz not null default now()
);

create table org_members (
  org_id uuid not null references organizations(id) on delete cascade,
  user_id uuid not null,
  role text not null default 'member',
  primary key (org_id, user_id)
);

alter table beacons add column org_id uuid references organizations(id);
alter table api_keys add column org_id uuid references organizations(id);
```

## Row-level security (Supabase)

Enable RLS on `beacons`, `sightings`, `gateways`. Policies restrict access by `org_id` for BAAS tiers; self-hosted instances can disable RLS or use permissive policies.

## Retention

Sightings grow unbounded. Recommended policies:
- Keep raw sightings for 90 days
- Downsample to hourly aggregates after 90 days
- Optional TimescaleDB retention policy to drop old chunks

## Indexes summary

| Table | Index | Purpose |
|-------|-------|---------|
| beacons | `idx_beacons_uuid` | Lookup by UUID |
| beacons | `idx_beacons_major_minor` | Group queries |
| sightings | `idx_sightings_beacon_ts` | Beacon history |
| sightings | `idx_sightings_gateway_ts` | Gateway history |
| sightings | `idx_sightings_ts` | Time-range map queries |
| api_keys | unique on `key_hash` | Auth lookup |
