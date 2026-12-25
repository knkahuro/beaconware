# Web — Beacon.io frontend

Landing page and dashboard UI for Beaconware.

## Landing page

`index.html` — static landing page explaining what Beaconware is, showing the open-source hardware + firmware stack, and linking to docs, firmware, CLI, and GitHub.

## Dashboard

`dashboard/` — device management UI. Device list, map view, metrics, settings, and health status. Consumes the Beacon.io ingestion API.

- `dashboard/index.html` — device table
- `dashboard/map.html` — map view consuming `GET /v1/map`
- `dashboard/metrics.html` — sensor metrics cards + per-device metrics table consuming `GET /v1/metrics`
- `dashboard/settings.html` — API key, preferences, danger zone
- `components/components.css` — shared component styles
- `components/components.js` — shared API fetch, status badge, toast utilities
- `js/dashboard.js` — device list (uses components.js)
- `js/map.js` — Leaflet map view (uses components.js)
- `js/metrics.js` — metrics cards + per-device table (uses components.js)
- `js/settings.js` — API key + preferences (uses components.js)
- `css/dashboard.css` — page-specific overrides (currently empty)

Static assets:

- `css/` — styles
- `js/` — minimal interactivity
- `assets/` — logos, diagrams, board photos

Backend API lives in `api/`.
