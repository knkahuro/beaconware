# Trackr — BeaconTrackr

End-user app for locating tracked assets and people via Beaconware beacon signals.

## Purpose

Consumer-facing mobile/web application that shows nearby tracked assets on a map, with proximity alerts and path history.

## Components

- `mobile/` — React Native / Flutter app (iOS + Android)
- `web/` — responsive web client
- `api-client/` — typed client for Beacon.io API

## Features

- Map view of nearby tracked assets
- Beacon assignment to tracked entities
- Proximity alerts (push notification when beacon comes within range)
- Path history for each tracked asset
- Fleet list with battery and signal status

## Integration

Connects to Beacon.io API for location lookups and beacon assignments.

Requires Bluetooth permission for foreground/background scanning on supported platforms.

## Roadmap

- Phase 3: basic map + asset lookup
- Later: proximity alerts, path history, multi-entity tracking