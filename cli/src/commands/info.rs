//! `beacon info` - read full telemetry and device info from a beacon over GATT

use crate::args::GlobalArgs;
use crate::ble;
use crate::config::Config;
use anyhow::Result;
use btleplug::api::Peripheral as _;

/// Connect to a beacon in config mode and print its advertisement + GATT characteristics.
pub async fn run(uuid: &str, timeout: u64, cfg: &Config, global: GlobalArgs) -> Result<()> {
    if !global.quiet && global.verbose {
        eprintln!("Looking for beacon {uuid} (timeout {timeout}s)...");
    }

    let adapter = ble::get_adapter(cfg).await?;
    let (beacon, chars) = ble::find_and_connect(&adapter, uuid, timeout).await?;

    println!("UUID:       {}", beacon.ibeacon.uuid);
    println!("Major:      {}", beacon.ibeacon.major);
    println!("Minor:      {}", beacon.ibeacon.minor);
    println!("TX Power:   {} dBm", beacon.ibeacon.tx_power);
    println!(
        "RSSI:       {}",
        beacon
            .rssi
            .map(|r| format!("{r} dBm"))
            .unwrap_or_else(|| "-".to_string())
    );
    println!("Address:    {}", beacon.address);

    if let Some(dev_info_char) = ble::find_char(&chars, ble::BW_CHAR_DEV_INFO_UUID) {
        if let Ok(raw) = beacon.peripheral.read(dev_info_char).await {
            if let Ok(val) = serde_json::from_slice::<serde_json::Value>(&raw) {
                println!(
                    "Firmware:   {}",
                    val.get("fw").and_then(|v| v.as_str()).unwrap_or("-")
                );
                println!(
                    "Hardware:   {}",
                    val.get("hw").and_then(|v| v.as_str()).unwrap_or("-")
                );
            }
        }
    }

    if let Some(tel_char) = ble::find_char(&chars, ble::BW_CHAR_TELEMETRY_UUID) {
        if let Ok(raw) = beacon.peripheral.read(tel_char).await {
            if let Some(t) = ble::parse_telemetry_msd(&raw) {
                println!(
                    "Battery:    {}",
                    t.battery
                        .map(|b| format!("{b}%"))
                        .unwrap_or_else(|| "-".to_string())
                );
                println!(
                    "Humidity:   {}",
                    t.humidity
                        .map(|h| format!("{h}%"))
                        .unwrap_or_else(|| "-".to_string())
                );
                println!(
                    "Temp:       {}",
                    t.temperature_c
                        .map(|c| format!("{c:.2} °C"))
                        .unwrap_or_else(|| "-".to_string())
                );
                println!("Motion:     {}", t.motion_counter);
                println!("Sequence:   {}", t.sequence);
            }
        }
    }

    let _ = beacon.peripheral.disconnect().await;
    Ok(())
}
