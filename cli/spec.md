# Beacon.exe CLI Specification

## Purpose

Cross-platform desktop tool to discover, configure, and flash Beaconware beacons over BLE and USB.

## Platforms

Build: Linux (primary CI), macOS, Windows  
Run: Linux, macOS, Windows  
Distribution: single static binary per platform, optional installers

## Language / stack

- Rust (cross-compilation, single static binary, `rumble`/`tokio` + `btleplug` for BLE)
- Alternative: Python with `bleak` if faster iteration is preferred

Decide by end of Phase 1.

## CLI interface

```
beacon <command> [options]
```

### Global options

| Option | Description |
|--------|-------------|
| `--verbose`, `-v` | Increase logging |
| `--quiet`, `-q` | Suppress non-essential output |
| `--help`, `-h` | Show help |
| `--version` | Show version |

### Commands

#### `scan`

Scan for nearby Beaconware beacons.

```
beacon scan [--duration SECONDS] [--filter UUID] [--format json|table]
```

Output (table): UUID, Major, Minor, RSSI, Battery, Temperature, Sequence  
Output (json): full advertisement payload per beacon

#### `info`

Read full telemetry from a specific beacon.

```
beacon info --uuid UUID [--timeout SECONDS]
```

Output: all advertisement fields + GATT characteristics (firmware version, battery, sensor calibration)

#### `config`

Write configuration to a beacon.

```
beacon config --uuid UUID [--new-uuid NEW_UUID] [--major MAJ] [--minor MIN] [--adv-interval MS] [--sleep-sec SEC]
```

Requires BLE connection (GATT configuration service).

#### `flash`

Flash firmware over USB (serial) or BLE OTA.

```
beacon flash [--uuid UUID --ota | --port PORT] --firmware PATH.bin
```

`--ota` uses BLE OTA service; otherwise uses USB serial bootloader (`--port` optional if auto-detected).

#### `fleet`

Bulk operations across multiple beacons (requires beacon firmware Beacon 2.0).

```
beacon fleet --csv PATH.csv [--dry-run]
```

CSV columns: uuid, major, minor, adv_interval  
`--dry-run` validates without writing.

#### `ota`

Initiate OTA update and monitor progress.

```
beacon ota --uuid UUID --firmware PATH.bin [--poll INTERVAL]
```

## BLE services

### Configuration service (connectable)

Service UUID: `0000beac-0000-1000-8000-00805f9b34fb` (128-bit)

Characteristics:
- `write_config` (`0000beac-0001-1000-8000-00805f9b34fb`, write) — set UUID/major/minor/adv_interval/sleep_sec (JSON)
- `read_telemetry` (`0000beac-0002-1000-8000-00805f9b34fb`, read, notify) — 11-byte Beaconware telemetry MSD
- `ota_control` (`0000beac-0003-1000-8000-00805f9b34fb`, write) — begin/end/abort OTA session
- `ota_data` (`0000beac-0004-1000-8000-00805f9b34fb`, write) — firmware chunks
- `device_info` (`0000beac-0005-1000-8000-00805f9b34fb`, read) — firmware version, hardware revision, battery

### Advertising (non-connectable)

See `docs/api/ble-frame.md`.

## Exit codes

| Code | Meaning |
|------|---------|
| 0 | Success |
| 1 | General error |
| 2 | Beacon not found |
| 3 | BLE adapter unavailable |
| 4 | Flash/OTA failed |
| 5 | Invalid arguments |

## Configuration file

Optional `~/.config/beaconware/config.toml`:

```toml
[ble]
adapter = "hci0"          # Linux only
scan_duration = 5

[output]
format = "table"          # table or json

[fleet]
default_csv = "beacons.csv"
```

## Security

- No secrets stored on disk
- Config writes require physical proximity (BLE range)
- OTA firmware images should be signed; signature verification enforced for beacons running firmware Beacon 2.0

## Roadmap alignment

- Firmware Beacon 1.0: CLI supports `scan`, `info`, `config`, `flash` (USB)
- Firmware Beacon 2.0: CLI adds `fleet`, `ota` (BLE), config file, signed OTA