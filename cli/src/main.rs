//! Beaconware CLI - Beacon provisioning tool
//!
//! Discover, configure and flash Beaconware beacons over BLE and USB.

mod args;
mod ble;
mod commands;
mod config;

use anyhow::Result;
use clap::Parser;

/// Typed exit codes matching cli/spec.md.
#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
pub enum ExitCode {
    General = 1,
    BeaconNotFound = 2,
    BleUnavailable = 3,
    FlashOrOtaFailed = 4,
    InvalidArgs = 5,
}

/// Error wrapper carrying a spec-defined process exit code.
#[derive(Debug)]
pub struct CliError {
    pub code: ExitCode,
    pub message: String,
}

impl CliError {
    pub fn new(code: ExitCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

impl std::fmt::Display for CliError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for CliError {}

#[tokio::main]
async fn main() {
    if let Err(err) = cli_main().await {
        eprintln!("error: {err}");
        let code = err
            .downcast_ref::<CliError>()
            .map(|e| e.code as i32)
            .unwrap_or(ExitCode::General as i32);
        std::process::exit(code);
    }
}

async fn cli_main() -> Result<()> {
    let cli = args::Cli::parse();
    let cfg = config::load()?;
    let global = cli.global;

    match cli.command {
        args::Commands::Scan {
            duration,
            filter,
            format,
        } => commands::scan::run(duration, filter, format, &cfg, global).await?,
        args::Commands::Info { uuid, timeout } => {
            commands::info::run(&uuid, timeout, &cfg, global).await?
        }
        args::Commands::Config {
            uuid,
            new_uuid,
            major,
            minor,
            adv_interval,
            sleep_sec,
        } => {
            commands::config::run(
                &uuid,
                new_uuid,
                major,
                minor,
                adv_interval,
                sleep_sec,
                &cfg,
                global,
            )
            .await?
        }
        args::Commands::Flash {
            uuid,
            port,
            firmware,
            ota,
        } => commands::flash::run(uuid.as_deref(), port.as_deref(), &firmware, ota, &cfg, global)
            .await?,
        args::Commands::Fleet { csv, dry_run } => {
            commands::fleet::run(csv, dry_run, &cfg, global).await?
        }
        args::Commands::Ota {
            uuid,
            firmware,
            poll,
        } => commands::ota::run(&uuid, &firmware, poll, &cfg, global).await?,
    }

    Ok(())
}
