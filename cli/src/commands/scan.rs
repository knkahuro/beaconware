//! `beacon scan` - discover nearby Beaconware beacons

use crate::args::{GlobalArgs, OutputFormat};
use crate::ble;
use crate::config::Config;
use anyhow::Result;
use serde::Serialize;

#[derive(Serialize)]
struct ScanOutputRow {
    uuid: String,
    major: u16,
    minor: u16,
    tx_power: i8,
    rssi: Option<i16>,
    address: String,
    connectable: bool,
    battery: Option<u8>,
    humidity: Option<u8>,
    temperature_c: Option<f32>,
    motion_counter: Option<u16>,
    sequence: Option<u16>,
}

/// Execute `beacon scan` and print discovered beacons as a table or JSON.
pub async fn run(
    duration: Option<u64>,
    filter: Option<String>,
    format: Option<OutputFormat>,
    cfg: &Config,
    global: GlobalArgs,
) -> Result<()> {
    let scan_duration = duration
        .or_else(|| cfg.ble.as_ref().and_then(|b| b.scan_duration))
        .unwrap_or(5);

    let output_format = format.unwrap_or_else(|| {
        match cfg.output.as_ref().and_then(|o| o.format.as_deref()) {
            Some("json") => OutputFormat::Json,
            _ => OutputFormat::Table,
        }
    });

    if !global.quiet && global.verbose {
        eprintln!("Scanning for {scan_duration}s...");
    }

    let adapter = ble::get_adapter(cfg).await?;
    let beacons = ble::scan_beacons(&adapter, scan_duration, filter.as_deref()).await?;

    if output_format == OutputFormat::Json {
        let rows: Vec<ScanOutputRow> = beacons
            .into_iter()
            .map(|b| ScanOutputRow {
                uuid: b.ibeacon.uuid,
                major: b.ibeacon.major,
                minor: b.ibeacon.minor,
                tx_power: b.ibeacon.tx_power,
                rssi: b.rssi,
                address: b.address,
                connectable: b.connectable,
                battery: b.telemetry.as_ref().and_then(|t| t.battery),
                humidity: b.telemetry.as_ref().and_then(|t| t.humidity),
                temperature_c: b.telemetry.as_ref().and_then(|t| t.temperature_c),
                motion_counter: b.telemetry.as_ref().map(|t| t.motion_counter),
                sequence: b.telemetry.as_ref().map(|t| t.sequence),
            })
            .collect();
        println!("{}", serde_json::to_string_pretty(&rows)?);
        return Ok(());
    }

    if beacons.is_empty() {
        if !global.quiet {
            println!("No beacons found.");
        }
        return Ok(());
    }

    println!(
        "{:<36}  {:>5}  {:>5}  {:>6}  {:>7}  {:>7}  {:>5}  {}",
        "UUID", "MAJOR", "MINOR", "RSSI", "BATTERY", "TEMP", "SEQ", "MODE"
    );
    for b in beacons {
        let rssi = b
            .rssi
            .map(|r| format!("{r}dBm"))
            .unwrap_or_else(|| "-".to_string());
        let bat = b
            .telemetry
            .as_ref()
            .and_then(|t| t.battery)
            .map(|v| format!("{v}%"))
            .unwrap_or_else(|| "-".to_string());
        let temp = b
            .telemetry
            .as_ref()
            .and_then(|t| t.temperature_c)
            .map(|v| format!("{v:.1}C"))
            .unwrap_or_else(|| "-".to_string());
        let seq = b
            .telemetry
            .as_ref()
            .map(|t| t.sequence.to_string())
            .unwrap_or_else(|| "-".to_string());
        let mode = if b.connectable { "config" } else { "beacon" };

        println!(
            "{:<36}  {:>5}  {:>5}  {:>6}  {:>7}  {:>7}  {:>5}  {}",
            b.ibeacon.uuid, b.ibeacon.major, b.ibeacon.minor, rssi, bat, temp, seq, mode
        );
    }

    Ok(())
}
