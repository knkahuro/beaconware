# Beaconware

Open-source beacon ecosystem — from ESP32 hardware to SaaS. Beaconware is a fully open stack for location, proximity and asset tracking, covering silicon, firmware, provisioning, ingestion, tracking apps and a managed service.

## What each piece does

| Package | Role |
|---------|------|
| `hardware/esp32` | Open PCB, enclosure and BOM for an ESP32-based beacon |
| `firmware/esp32` | Beacon firmware running on ESP32 (BLE advertisement + telemetry) |
| `cli` | `Beacon.exe` — cross-platform desktop tool to provision, configure and flash beacons |
| `api` | `Beacon.io` — REST + WebSocket ingestion API and gateway capture service |
| `web` | `Beacon.io` frontend — landing page + fleet management dashboard |
| `trackr` | `BeaconTrackr` — end-user app to locate assets/people via beacon signals |
| `saas` | `Beacons_As_A_Service (BAAS)` — managed cloud offering (paid hosted tier) |
| `docs` | Guides, API specs, hardware reference and contribution docs |

## Hardware (ESP32)

- MCU: ESP32 (BLE 5.x)
- Power: low power (power source TBD)
- Sensors: temperature, motion (accelerometer)
- Advertising: BLE iBeacon/Eddystone-compatible frames + custom telemetry
- Open PCB + 3D-printable enclosure (OSHWA-aligned)

See `hardware/esp32` for schematics, Gerbers, BOM and enclosure STL files.

## CLI — Beacon.exe

Desktop provisioning tool that discovers nearby beacons, reads telemetry, sets UUID/major/minor, and flashes firmware over BLE or USB.

See `cli`.

## Firmware — OpenBeacon

ESP32 beacon firmware that broadcasts BLE beacon advertisements, reads on-board sensors (temperature, motion), exposes a configuration service over BLE for the CLI and supports OTA updates.

Versioning follows `Beacon x.x` — `Beacon 1.0` is the original beacon firmware; `Beacon 2.0` adds multi-beacon support and OTA flash.

See `firmware/esp32` for platformio/ESP-IDF project and build instructions.

## Web — Beacon.io

Ingestion API + web dashboard. Gateways and phones forward beacon sightings; the API stores and serves location events. The dashboard visualizes fleet health and beacon positions on a map.

See `web`.

## Trackr — BeaconTrackr

Consumer-facing app that locates tracked assets and people by triangulating beacon signals received from nearby phones/gateways.

See `trackr`.

## SAAS — BAAS(Beacons As A service)

Managed hosted tier of Beacon.io with SLA, billing and multi-tenant organizations. Self-hosted remains free and open.

See `saas`.

## Repository layout

```
beaconware/
├── README.md
├── ROADMAP.md
├── LICENSE
├── CODE_OF_CONDUCT.md
├── CONTRIBUTING.md
├── hardware/
│   └── esp32/          # PCB, enclosure, BOM
├── firmware/
│   └── esp32/          # ESP32 beacon firmware
├── cli/                # Beacon.exe desktop tool
├── web/                # Beacon.io API + dashboard
├── trackr/             # BeaconTrackr app
├── saas/               # BAAS managed service
└── docs/               # Guides and specs
```

## License

- Software: MIT
- Hardware: CERN Open Hardware License v2 (or Solderpad)

## Contributing

See `CONTRIBUTING.md` and `docs`. Open issues for bugs, features and hardware revisions.