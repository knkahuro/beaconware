# Beaconware Roadmap

Milestones for the open-source beacon ecosystem (ESP32 hardware + software stack).

## Phase 1 — Foundation (Months 0–3)

**Goal:** A working ESP32 beacon that can be discovered and configured.

- [ ] Define BLE advertisement frame format (UUID, major, minor, telemetry)
- [ ] Design ESP32 beacon PCB (schematic + Gerbers) in `hardware/esp32`
- [ ] Order first prototype batch
- [ ] Implement ESP32 firmware: BLE beacon advertising + sensor reads in `firmware/esp32`
- [ ] Build `cli` (Beacon.exe v1.0): discover, read telemetry, set UUID/major/minor
- [ ] Document flashing and provisioning flow in `docs`

**Exit criteria:** One ESP32 beacon board broadcasts; the CLI can configure it over BLE/USB.

## Phase 2 — Connectivity (Months 3–6)

**Goal:** Beacon sightings reach a backend and are viewable on a dashboard.

- [ ] Implement ingestion API in `api` (REST + WebSocket for sightings)
- [ ] Build gateway capture service in `api/ingest` (phone/gateway forwards beacons to API)
- [ ] Build `Beacon.io` web dashboard in `web/dashboard`: fleet list, map view, health status
- [ ] Add API key auth and rate limiting
- [ ] Publish API spec in `docs/api`

**Exit criteria:** Gateways send sightings to Beacon.io; dashboard shows beacon locations.

## Phase 3 — Tracking App (Months 6–9)

**Goal:** End users can locate tracked assets/people.

- [ ] Build `BeaconTrackr` mobile/web app in `trackr`
- [ ] Integrate with Beacon.io API for location lookups
- [ ] Add proximity alerts and path history
- [ ] Add beacon assignment to tracked entities

**Exit criteria:** Users can open Trackr and see nearby tracked assets on a map.

## Phase 4 — Managed Service (Months 12–15)

**Goal:** Offer BAAS as a paid hosted tier.

- [ ] Provision multi-tenant SaaS deployment in `saas`
- [ ] Add billing, org management and SLA monitoring
- [ ] Keep self-hosted Beacon.io free and open (MIT)
- [ ] Launch BAAS landing page and onboarding

**Exit criteria:** First paying BAAS customer onboarded.

## Ongoing

- Hardware revisions (PCB v2, enclosure updates)
- Firmware OTA and security hardening
- New beacon sensors and LoRa backhaul option
- Community contributions via issues and PRs

## License

Software: MIT | Hardware: CERN-OHL v2