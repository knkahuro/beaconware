//! Configuration file loading

use anyhow::Result;
use dirs::config_dir;
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Deserialize, Default)]
pub struct Config {
    pub ble: Option<BleSection>,
    pub output: Option<OutputSection>,
    pub fleet: Option<FleetSection>,
}

#[derive(Debug, Deserialize, Default)]
pub struct BleSection {
    pub adapter: Option<String>,
    pub scan_duration: Option<u64>,
}

#[derive(Debug, Deserialize, Default)]
pub struct OutputSection {
    pub format: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
pub struct FleetSection {
    pub default_csv: Option<String>,
}

pub fn load() -> Result<Config> {
    let mut path = config_dir().unwrap_or_else(|| PathBuf::from("."));
    path.push("beaconware");
    path.push("config.toml");

    if path.exists() {
        let contents = std::fs::read_to_string(&path)?;
        let cfg: Config = toml::from_str(&contents)?;
        Ok(cfg)
    } else {
        Ok(Config::default())
    }
}
