//! Shared BLE adapter, frame parsing, and GATT helpers built on btleplug.

use crate::config::Config;
use crate::{CliError, ExitCode};
use anyhow::Result;
use btleplug::api::{Central, Characteristic, Manager as _, Peripheral as _, ScanFilter};
use btleplug::platform::{Adapter, Manager, Peripheral};
use serde::Serialize;
use std::time::Duration;
use uuid::Uuid;

pub const APPLE_COMPANY_ID: u16 = 0x004C;
pub const BW_COMPANY_ID: u16 = 0xFFFF;

/// Recommended ATT payload chunk size for BLE OTA `WriteWithoutResponse`.
#[allow(dead_code)]
pub const OTA_CHUNK_SIZE: usize = 200;

pub const BW_SERVICE_UUID: Uuid = Uuid::from_u128(0x0000beac_0000_1000_8000_00805f9b34fb);
pub const BW_CHAR_WRITE_CFG_UUID: Uuid = Uuid::from_u128(0x0000beac_0001_1000_8000_00805f9b34fb);
pub const BW_CHAR_TELEMETRY_UUID: Uuid = Uuid::from_u128(0x0000beac_0002_1000_8000_00805f9b34fb);
#[allow(dead_code)]
pub const BW_CHAR_OTA_CTRL_UUID: Uuid = Uuid::from_u128(0x0000beac_0003_1000_8000_00805f9b34fb);
#[allow(dead_code)]
pub const BW_CHAR_OTA_DATA_UUID: Uuid = Uuid::from_u128(0x0000beac_0004_1000_8000_00805f9b34fb);
pub const BW_CHAR_DEV_INFO_UUID: Uuid = Uuid::from_u128(0x0000beac_0005_1000_8000_00805f9b34fb);

/// Parsed standard Apple iBeacon advertisement payload.
#[derive(Debug, Clone, Serialize)]
pub struct IBeaconFrame {
    pub uuid: String,
    pub major: u16,
    pub minor: u16,
    pub tx_power: i8,
}

/// Parsed Beacon 2.0 / GATT telemetry payload.
#[derive(Debug, Clone, Serialize)]
pub struct TelemetryFrame {
    pub battery: Option<u8>,
    pub humidity: Option<u8>,
    pub temperature_c: Option<f32>,
    pub motion_counter: u16,
    pub sequence: u16,
}

/// A Beaconware beacon discovered during a BLE scan.
#[derive(Debug, Clone)]
pub struct DiscoveredBeacon {
    pub address: String,
    pub local_name: Option<String>,
    pub rssi: Option<i16>,
    pub ibeacon: IBeaconFrame,
    pub telemetry: Option<TelemetryFrame>,
    pub connectable: bool,
    pub peripheral: Peripheral,
}

/// Normalize a UUID string by stripping hyphens and lowercasing for comparison.
pub fn normalize_uuid(s: &str) -> String {
    s.chars()
        .filter(|c| *c != '-')
        .flat_map(|c| c.to_lowercase())
        .collect()
}

/// Parse an Apple iBeacon payload (23 bytes following Company ID `0x004C`).
pub fn parse_ibeacon(data: &[u8]) -> Option<IBeaconFrame> {
    if data.len() < 23 || data[0] != 0x02 || data[1] != 0x15 {
        return None;
    }
    let uuid = Uuid::from_slice(&data[2..18]).ok()?.hyphenated().to_string();
    let major = u16::from_be_bytes([data[18], data[19]]);
    let minor = u16::from_be_bytes([data[20], data[21]]);
    let tx_power = data[22] as i8;

    Some(IBeaconFrame {
        uuid,
        major,
        minor,
        tx_power,
    })
}

/// Parse a Beacon 2.0 telemetry payload (9 bytes following Company ID `0xFFFF`).
pub fn parse_telemetry(data: &[u8]) -> Option<TelemetryFrame> {
    if data.len() < 9 || data[0] != 0x01 {
        return None;
    }
    let battery = if data[1] == 0xFF { None } else { Some(data[1]) };
    let humidity = if data[2] == 0xFF { None } else { Some(data[2]) };
    let temp_raw = i16::from_le_bytes([data[3], data[4]]);
    let temperature_c = if temp_raw == i16::MIN {
        None
    } else {
        Some(temp_raw as f32 / 100.0)
    };
    let motion_counter = u16::from_le_bytes([data[5], data[6]]);
    let sequence = u16::from_le_bytes([data[7], data[8]]);

    Some(TelemetryFrame {
        battery,
        humidity,
        temperature_c,
        motion_counter,
        sequence,
    })
}

/// Parse a full 11-byte GATT `read_telemetry` MSD buffer (including `0xFF 0xFF` header).
pub fn parse_telemetry_msd(msd: &[u8]) -> Option<TelemetryFrame> {
    if msd.len() >= 11 && msd[0] == 0xFF && msd[1] == 0xFF {
        parse_telemetry(&msd[2..])
    } else {
        parse_telemetry(msd)
    }
}

/// Acquire the configured BLE adapter (or the first available adapter).
pub async fn get_adapter(cfg: &Config) -> Result<Adapter> {
    let manager = Manager::new().await.map_err(|e| {
        CliError::new(
            ExitCode::BleUnavailable,
            format!("failed to initialize BLE manager: {e}"),
        )
    })?;

    let adapters = manager.adapters().await.map_err(|e| {
        CliError::new(
            ExitCode::BleUnavailable,
            format!("failed to list BLE adapters: {e}"),
        )
    })?;

    if adapters.is_empty() {
        return Err(CliError::new(
            ExitCode::BleUnavailable,
            "no BLE adapter available",
        )
        .into());
    }

    if let Some(target) = cfg.ble.as_ref().and_then(|b| b.adapter.as_deref()) {
        for adapter in &adapters {
            if let Ok(info) = adapter.adapter_info().await {
                if info.contains(target) {
                    return Ok(adapter.clone());
                }
            }
        }
        return Err(CliError::new(
            ExitCode::BleUnavailable,
            format!("configured BLE adapter '{target}' not found"),
        )
        .into());
    }

    Ok(adapters.into_iter().next().unwrap())
}

/// Scan for nearby iBeacon / Beaconware devices for `duration_secs`.
pub async fn scan_beacons(
    adapter: &Adapter,
    duration_secs: u64,
    filter_uuid: Option<&str>,
) -> Result<Vec<DiscoveredBeacon>> {
    adapter
        .start_scan(ScanFilter::default())
        .await
        .map_err(|e| CliError::new(ExitCode::BleUnavailable, format!("BLE scan failed: {e}")))?;

    tokio::time::sleep(Duration::from_secs(duration_secs)).await;
    let _ = adapter.stop_scan().await;

    let peripherals = adapter.peripherals().await?;
    let target_norm = filter_uuid.map(normalize_uuid);
    let mut results = Vec::new();

    for p in peripherals {
        let Some(props) = p.properties().await? else {
            continue;
        };
        let Some(apple_data) = props.manufacturer_data.get(&APPLE_COMPANY_ID) else {
            continue;
        };
        let Some(ibeacon) = parse_ibeacon(apple_data) else {
            continue;
        };

        if let Some(ref want) = target_norm {
            if normalize_uuid(&ibeacon.uuid) != *want {
                continue;
            }
        }

        let telemetry = props
            .manufacturer_data
            .get(&BW_COMPANY_ID)
            .and_then(|d| parse_telemetry(d));

        let connectable = props.services.contains(&BW_SERVICE_UUID);

        results.push(DiscoveredBeacon {
            address: props.address.to_string(),
            local_name: props.local_name,
            rssi: props.rssi,
            ibeacon,
            telemetry,
            connectable,
            peripheral: p,
        });
    }

    Ok(results)
}

/// Find a specific beacon by UUID, connect to its GATT server, and discover characteristics.
pub async fn find_and_connect(
    adapter: &Adapter,
    target_uuid: &str,
    timeout_secs: u64,
) -> Result<(DiscoveredBeacon, Vec<Characteristic>)> {
    let scan_secs = timeout_secs.clamp(1, 5);
    let beacons = scan_beacons(adapter, scan_secs, Some(target_uuid)).await?;

    let beacon = beacons.into_iter().next().ok_or_else(|| {
        CliError::new(
            ExitCode::BeaconNotFound,
            format!("beacon {target_uuid} not found within {scan_secs}s"),
        )
    })?;

    if !beacon.connectable {
        return Err(CliError::new(
            ExitCode::BeaconNotFound,
            format!(
                "beacon {target_uuid} found, but not in config mode — press the button on GPIO 0 or power-cycle it to open the 60s config window"
            ),
        )
        .into());
    }

    beacon.peripheral.connect().await.map_err(|e| {
        CliError::new(
            ExitCode::General,
            format!("failed to connect to beacon {target_uuid}: {e}"),
        )
    })?;

    beacon.peripheral.discover_services().await.map_err(|e| {
        CliError::new(
            ExitCode::General,
            format!("GATT service discovery failed: {e}"),
        )
    })?;

    let chars = beacon.peripheral.characteristics();
    let has_service = chars.iter().any(|c| c.service_uuid == BW_SERVICE_UUID);
    if !has_service {
        let _ = beacon.peripheral.disconnect().await;
        return Err(CliError::new(
            ExitCode::General,
            "connected device does not expose the Beaconware GATT service",
        )
        .into());
    }

    Ok((beacon, chars.into_iter().collect()))
}

/// Find a characteristic by UUID from a discovered characteristic list.
pub fn find_char<'a>(chars: &'a [Characteristic], uuid: Uuid) -> Option<&'a Characteristic> {
    chars.iter().find(|c| c.uuid == uuid)
}
