//! CLI argument definitions aligned with cli/spec.md.

use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser, Debug)]
#[command(name = "beacon")]
#[command(about = "Discover, configure and flash Beaconware beacons")]
#[command(version = "0.1.0")]
pub struct Cli {
    #[command(flatten)]
    pub global: GlobalArgs,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(clap::Args, Debug, Clone, Copy)]
pub struct GlobalArgs {
    #[arg(short = 'v', long = "verbose", global = true)]
    pub verbose: bool,

    #[arg(short = 'q', long = "quiet", global = true)]
    pub quiet: bool,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Scan for nearby Beaconware beacons.
    Scan {
        #[arg(long)]
        duration: Option<u64>,

        #[arg(long)]
        filter: Option<String>,

        #[arg(long, value_enum)]
        format: Option<OutputFormat>,
    },
    /// Read full telemetry from a specific beacon.
    Info {
        #[arg(long)]
        uuid: String,

        #[arg(long, default_value_t = 10)]
        timeout: u64,
    },
    /// Write configuration to a beacon over BLE GATT.
    Config {
        #[arg(long)]
        uuid: String,

        #[arg(long)]
        new_uuid: Option<String>,

        #[arg(long)]
        major: Option<u16>,

        #[arg(long)]
        minor: Option<u16>,

        #[arg(long)]
        adv_interval: Option<u32>,

        #[arg(long)]
        sleep_sec: Option<u16>,
    },
    /// Flash firmware over USB serial or BLE OTA.
    Flash {
        #[arg(long)]
        uuid: Option<String>,

        #[arg(long)]
        port: Option<String>,

        #[arg(long)]
        firmware: String,

        #[arg(long)]
        ota: bool,
    },
    /// Bulk configure multiple beacons from a CSV file.
    Fleet {
        #[arg(long)]
        csv: Option<String>,

        #[arg(long)]
        dry_run: bool,
    },
    /// Initiate a BLE OTA update and monitor progress.
    Ota {
        #[arg(long)]
        uuid: String,

        #[arg(long)]
        firmware: String,

        #[arg(long, default_value_t = 2)]
        poll: u64,
    },
}

#[derive(ValueEnum, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OutputFormat {
    #[default]
    Table,
    Json,
}
