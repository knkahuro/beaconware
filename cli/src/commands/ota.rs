//! `beacon ota` - initiate and monitor BLE OTA update

use crate::args::GlobalArgs;
use crate::config::Config;
use anyhow::Result;

pub async fn run(
    uuid: &str,
    firmware: &str,
    poll: u64,
    _cfg: &Config,
    global: GlobalArgs,
) -> Result<()> {
    if !global.quiet {
        println!("Starting OTA update for beacon {uuid} with {firmware}...");
        println!("Polling every {poll}s...");
        println!("Stub: OTA not implemented");
    }
    // TODO: implement BLE OTA session and progress polling
    Ok(())
}
