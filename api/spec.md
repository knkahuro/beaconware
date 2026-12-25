# API Endpoint Specification — Beacon.io

Base path: `/v1`  
Content-Type: `application/json`  
Auth: `Authorization: Bearer <api_key>`

## Endpoints

### POST /v1/sightings

Ingest a single beacon sighting from a gateway or phone.

**Request**
```json
{
  "beacon_uuid": "string",
  "major": 0,
  "minor": 0,
  "rssi": -56,
  "battery": 100,
  "humidity": 75,
  "temperature": 23.5,
  "gateway_id": "string",
  "gateway_lat": 0.0,
  "gateway_lon": 0.0,
  "ts": "2026-12-22T10:00:00Z"
}
```

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| beacon_uuid | string | yes | 128-bit beacon UUID |
| major | integer | no | Beacon major group |
| minor | integer | no | Beacon minor id |
| rssi | integer | no | Received signal strength (dBm) |
| battery | integer | no | Battery percent 0–100 |
| humidity | integer | no | Relative humidity percent 0–100 |
| temperature | number | no | Temperature in Celsius |
| gateway_id | string | yes | Gateway or phone id |
| gateway_lat | number | no | Gateway latitude |
| gateway_lon | number | no | Gateway longitude |
| ts | string | yes | ISO-8601 timestamp |

**Response** — `201 Created`
```json
{
  "id": "string",
  "status": "accepted"
}
```

### GET /v1/beacons

List registered beacons with last known position.

**Query params**
- `limit` (int, default 50, max 1000)
- `offset` (int, default 0)
- `uuid` (string, optional filter)

**Response** — `200 OK`
```json
{
  "beacons": [
    {
      "uuid": "string",
      "major": 0,
      "minor": 0,
      "name": "string",
      "last_seen": "2026-12-22T10:00:00Z",
      "last_rssi": -56,
      "last_lat": 0.0,
      "last_lon": 0.0,
      "battery": 100,
      "humidity": 75,
      "temperature": 23.5,
      "motion_events": 12
    }
  ],
  "total": 100
}
```

### GET /v1/beacons/:uuid

Get beacon details and recent sighting history.

**Path params**
- `uuid` — beacon UUID

**Query params**
- `limit` (int, default 50)

**Response** — `200 OK`
```json
{
  "uuid": "string",
  "major": 0,
  "minor": 0,
  "name": "string",
  "registered_at": "2026-12-22T09:00:00Z",
  "last_seen": "2026-12-22T10:00:00Z",
  "sightings": [
    {
      "id": "string",
      "rssi": -56,
      "battery": 100,
      "humidity": 75,
      "temperature": 23.5,
      "gateway_id": "string",
      "gateway_lat": 0.0,
      "gateway_lon": 0.0,
      "ts": "2026-12-22T10:00:00Z"
    }
  ]
}
```

### GET /v1/map

Return recent beacon positions for map rendering.

**Query params**
- `bbox` (string, `min_lon,min_lat,max_lon,max_lat`, optional)
- `since` (string, ISO-8601, optional)
- `limit` (int, default 500)

**Response** — `200 OK`
```json
{
  "beacons": [
    {
      "uuid": "string",
      "major": 0,
      "minor": 0,
      "lat": 0.0,
      "lon": 0.0,
      "rssi": -56,
      "ts": "2026-12-22T10:00:00Z"
    }
  ]
}
```

### WebSocket /v1/stream

Real-time sighting feed.

**Connect** with `Authorization: Bearer <api_key>` query param or header.

**Message** (server → client) on each new sighting:
```json
{
  "type": "sighting",
  "data": {
    "id": "string",
    "beacon_uuid": "string",
    "major": 0,
    "minor": 0,
    "rssi": -56,
    "ts": "2026-12-22T10:00:00Z"
  }
}
```

### GET /v1/metrics

Aggregate sensor metrics across all beacons or a filtered subset.

**Query params**
- `since` (string, ISO-8601, optional, default 24h ago)
- `until` (string, ISO-8601, optional, default now)
- `uuid` (string, optional filter by beacon)

**Response** — `200 OK`
```json
{
  "period": { "since": "2026-12-21T10:00:00Z", "until": "2026-12-22T10:00:00Z" },
  "beacons": {
    "total": 50,
    "active": 42,
    "offline": 8
  },
  "temperature": {
    "min": 18.2,
    "max": 26.7,
    "avg": 22.4,
    "unit": "celsius"
  },
  "motion": {
    "event_count": 1247,
    "unit": "events"
  },
  "battery": {
    "avg": 78.5,
    "min": 32,
    "max": 100,
    "low_count": 3,
    "unit": "percent"
  },
  "sightings": {
    "count": 8934,
    "per_hour": 372
  }
}
```

### GET /v1/beacons/:uuid/metrics

Per-beacon sensor metric history.

**Path params**
- `uuid` — beacon UUID

**Query params**
- `since` (string, ISO-8601, optional)
- `until` (string, ISO-8601, optional)
- `interval` (string, `hour` or `day`, default `hour`)

**Response** — `200 OK`
```json
{
  "uuid": "string",
  "interval": "hour",
  "points": [
    {
      "ts": "2026-12-22T10:00:00Z",
      "temperature": 22.4,
      "motion_events": 45,
      "battery": 78,
      "rssi": -56
    }
  ]
}
```

## Error responses

```json
{
  "error": "string",
  "message": "string",
  "code": 0
}
```

| HTTP status | Meaning |
|-------------|---------|
| 400 | Invalid request body |
| 401 | Missing or invalid API key |
| 403 | API key lacks permission |
| 404 | Beacon not found |
| 429 | Rate limit exceeded |
| 500 | Server error |

## Rate limits

- Default: 100 requests per minute per API key
- Sightings ingestion: 1000 per minute per gateway_id

## API keys

Created via the dashboard or BAAS onboarding. Each key has a name, rate limit tier, and optional scope (read-only vs read-write).