//! `beacon fleet` - bulk configure multiple beacons

use crate::args::GlobalArgs;
use crate::config::Config;
use anyhow::Result;

pub async fn run(
    csv: Option<String>,
    dry_run: bool,
    cfg: &Config,
    global: GlobalArgs,
) -> Result<()> {
    let csv_path = csv
        .filter(|s| !s.is_empty())
        .or_else(|| cfg.fleet.as_ref().and_then(|f| f.default_csv.clone()))
        .unwrap_or_else(|| "beacons.csv".to_string());

    if !global.quiet {
        if dry_run {
            println!("Dry-run: would read fleet config from {csv_path}");
        } else {
            println!("Reading fleet config from {csv_path}...");
        }
        println!("Stub: fleet config not implemented");
    }
    // TODO: parse CSV and configure each beacon
    Ok(())
}
