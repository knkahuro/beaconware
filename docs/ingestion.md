# API — Beacon.io ingestion backend

REST + WebSocket ingestion API and gateway capture service for Beaconware beacon fleet management.

## Purpose

Receive beacon sightings from gateways and phones, store location events, and expose them through a REST API and WebSocket feed.

## Components

- `api/` — REST + WebSocket ingestion API
- `ingest/` — gateway capture service (forwards sightings to API)

## API overview

### `POST /v1/sightings`

Ingest a single beacon sighting from a gateway.

### `GET /v1/beacons`

List registered beacons with last known position.

### `GET /v1/beacons/:uuid`

Get beacon details and sighting history.

### `GET /v1/map`

Return recent beacon positions for map rendering.

## Auth

API key in `Authorization: Bearer <key>` header. Rate-limited per key.

## Deployment

Self-hosted (free, open) or via BAAS managed tier.

See `docs/api/ble-frame.md` for the BLE frame spec.
