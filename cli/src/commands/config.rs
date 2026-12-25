//! `beacon config` - write configuration to a beacon over BLE GATT

use crate::args::GlobalArgs;
use crate::ble;
use crate::config::Config;
use crate::{CliError, ExitCode};
use anyhow::Result;
use btleplug::api::{Peripheral as _, WriteType};
use serde_json::json;
use uuid::Uuid;

/// Validate configuration flags and write them as JSON to `write_config`.
#[allow(clippy::too_many_arguments)]
pub async fn run(
    uuid: &str,
    new_uuid: Option<String>,
    major: Option<u16>,
    minor: Option<u16>,
    adv_interval: Option<u32>,
    sleep_sec: Option<u16>,
    cfg: &Config,
    global: GlobalArgs,
) -> Result<()> {
    let mut payload = serde_json::Map::new();

    if let Some(u) = new_uuid {
        let parsed = Uuid::parse_str(&u).map_err(|_| {
            CliError::new(ExitCode::InvalidArgs, format!("invalid --new-uuid '{u}'"))
        })?;
        payload.insert("uuid".into(), json!(parsed.hyphenated().to_string()));
    }
    if let Some(m) = major {
        payload.insert("major".into(), json!(m));
    }
    if let Some(m) = minor {
        payload.insert("minor".into(), json!(m));
    }
    if let Some(interval) = adv_interval {
        if !(100..=10000).contains(&interval) {
            return Err(CliError::new(
                ExitCode::InvalidArgs,
                "--adv-interval must be between 100 and 10000 ms",
            )
            .into());
        }
        payload.insert("adv_interval".into(), json!(interval));
    }
    if let Some(s) = sleep_sec {
        payload.insert("sleep_sec".into(), json!(s));
    }

    if payload.is_empty() {
        return Err(CliError::new(
            ExitCode::InvalidArgs,
            "specify at least one option (--new-uuid, --major, --minor, --adv-interval, --sleep-sec)",
        )
        .into());
    }

    let adapter = ble::get_adapter(cfg).await?;
    let (beacon, chars) = ble::find_and_connect(&adapter, uuid, 10).await?;

    let write_char = ble::find_char(&chars, ble::BW_CHAR_WRITE_CFG_UUID).ok_or_else(|| {
        CliError::new(
            ExitCode::General,
            "write_config GATT characteristic not found on beacon",
        )
    })?;

    let json_bytes = serde_json::to_vec(&serde_json::Value::Object(payload))?;
    beacon
        .peripheral
        .write(write_char, &json_bytes, WriteType::WithResponse)
        .await
        .map_err(|e| CliError::new(ExitCode::General, format!("GATT write failed: {e}")))?;

    let _ = beacon.peripheral.disconnect().await;

    if !global.quiet {
        println!("Configuration written to beacon {uuid}");
    }
    Ok(())
}
