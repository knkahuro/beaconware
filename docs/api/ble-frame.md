# BLE Advertisement Frame Specification

## Overview

Beaconware uses a two-tier advertising model built on **standard Apple iBeacon** so that all beacons are natively compatible with existing iBeacon scanners and mobile OS APIs:

- **Beacon 1.0 (Identity only):** Broadcasts a standard 30-byte iBeacon primary advertisement (`ADV_NONCONN_IND`). Configuration and sensor reads are available over the connectable GATT service during the 60-second config window.
- **Beacon 2.0 (Identity + Telemetry):** Broadcasts the exact same standard iBeacon primary advertisement (`ADV_SCAN_IND`) and attaches a **Scan Response (`SCAN_RSP`)** packet carrying Beaconware sensor telemetry.

---

## Primary Advertisement — Standard iBeacon (Beacon 1.0 & 2.0)

Fits in 30 of the 31 bytes allowed in a legacy BLE advertising packet:

1. **Flags AD (`3` bytes):** `02 01 06` (LE General Discoverable, BR/EDR Not Supported)
2. **Manufacturer Specific Data AD (`27` bytes):**

| Offset | Size | Field | Value / Description |
|--------|------|-------|---------------------|
| 0 | 1 | AD Length | `0x1A` (26 bytes) |
| 1 | 1 | AD Type | `0xFF` (Manufacturer Specific Data) |
| 2 | 2 | Company ID | `0x4C 0x00` (Apple `0x004C`, little-endian) |
| 4 | 1 | iBeacon Type | `0x02` |
| 5 | 1 | Data Length | `0x15` (21 bytes) |
| 6 | 16 | UUID | 128-bit beacon instance identifier |
| 22 | 2 | Major | Grouping identifier (network byte order) |
| 24 | 2 | Minor | Individual beacon identifier (network byte order) |
| 26 | 1 | Calibrated TX Power | RSSI at 1 meter, signed 8-bit int |

---

## Scan Response (`SCAN_RSP`) — Telemetry (Beacon 2.0)

When a scanner sends a `SCAN_REQ`, Beacon 2.0 replies with a `SCAN_RSP` packet containing:

1. **Complete Local Name AD (`12` bytes, optional):** `0B 09` + `"Beaconware"`
2. **Beaconware Telemetry MSD AD (`13` bytes):**

| Offset | Size | Field | Description |
|--------|------|-------|-------------|
| 0 | 1 | AD Length | `0x0C` (12 bytes) |
| 1 | 1 | AD Type | `0xFF` (Manufacturer Specific Data) |
| 2 | 2 | Company ID | `0xFF 0xFF` (reserved/experimental `0xFFFF`, little-endian) |
| 4 | 1 | Frame Type | `0x01` = Beaconware telemetry |
| 5 | 1 | Battery Level | Percentage 0–100, `0xFF` = unknown |
| 6 | 1 | Humidity | Relative humidity %, `0xFF` = unknown |
| 7 | 2 | Temperature | Degrees Celsius × 100, signed 16-bit little-endian (`0x8000` = unknown) |
| 9 | 2 | Motion Counter | Incremented on accelerometer event, little-endian, wraps at `0xFFFF` |
| 11 | 2 | Sequence Number | Incremented per wake/adv cycle, little-endian, wraps at `0xFFFF` |

Total `SCAN_RSP` size: **25 bytes** (with name) or **13 bytes** (telemetry only), well within the 31-byte limit.

---

## Advertising parameters

| Parameter | Beacon 1.0 | Beacon 2.0 |
|-----------|------------|------------|
| Normal mode PDU | `ADV_NONCONN_IND` | `ADV_SCAN_IND` (supports `SCAN_RSP`) |
| Config window PDU (60s on boot/button) | `ADV_IND` (connectable GATT) | `ADV_IND` (connectable GATT) |
| Advertising interval | 100 ms (configurable 100 ms–10 s) | 100 ms (configurable 100 ms–10 s) |
| Channel mask | 37, 38, 39 (all three) | 37, 38, 39 (all three) |
| Own address type | Random static | Random static |

---

## Example payloads (hex)

### Primary iBeacon MSD (25 bytes after AD header)
```
4C 00 02 15 11223344-5566-7788-99AA-BBCCDDEEFF00 0001 0002 C8
```
- Company ID: `0x004C` (Apple)
- Type / Len: `0x02 0x15`
- UUID: `11223344-5566-7788-99AA-BBCCDDEEFF00`
- Major: `0x0001`, Minor: `0x0002`
- TX Power: `0xC8` (-56 dBm)

### Beacon 2.0 `SCAN_RSP` Telemetry MSD (11 bytes after AD header)
```
FF FF 01 64 4B 2E 09 05 00 3B 00
```
- Company ID: `0xFFFF`, Frame Type: `0x01`
- Battery: `0x64` (100%)
- Humidity: `0x4B` (75%)
- Temperature: `0x092E` little-endian = `2350` (23.50 °C)
- Motion Counter: `0x0005` (5)
- Sequence Number: `0x003B` (59)

---

## Security considerations

- Advertisements and `SCAN_RSP` payloads are unencrypted and unauthenticated.
- Do not place secrets or PII in either packet.
- Configuration and OTA updates require physical proximity via the 60-second connectable GATT window.