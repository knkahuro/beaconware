//! `beacon flash` - flash firmware over USB serial or BLE OTA

use crate::args::GlobalArgs;
use crate::config::Config;
use crate::{CliError, ExitCode};
use anyhow::Result;

pub async fn run(
    uuid: Option<&str>,
    port: Option<&str>,
    firmware: &str,
    ota: bool,
    _cfg: &Config,
    global: GlobalArgs,
) -> Result<()> {
    if ota {
        let target_uuid = uuid.ok_or_else(|| {
            CliError::new(ExitCode::InvalidArgs, "--uuid is required when using --ota")
        })?;
        if !global.quiet {
            println!("OTA flashing beacon {target_uuid} with {firmware}...");
            println!("Stub: BLE OTA flash not implemented");
        }
    } else {
        let port_label = port.unwrap_or("auto");
        if !global.quiet {
            println!("USB flashing port {port_label} with {firmware}...");
            println!("Stub: USB serial flash not implemented");
        }
    }
    Ok(())
}
