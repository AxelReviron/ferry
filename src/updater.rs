use anyhow::Context;
use self_update::check_interval::UpdateCheckGuard;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{fs, io};

const LATEST_VERSION_FILE: &str = "latest-version";
const LAST_CHECK_FILE: &str = "last-check";
const UPDATE_CHECK_INTERVAL: Duration = Duration::from_hours(24);

pub fn notify_if_update_available() {
    let current_version = self_update::cargo_crate_version!();

    let Ok(latest_version) = read_latest_version() else {
        return;
    };

    if let Ok(true) = self_update::version::bump_is_greater(current_version, &latest_version) {
        let _ = writeln!(
            io::stderr(),
            "Ferry can be updated {current_version} => {latest_version}\nRun ferry self-update"
        );
    }
}

fn read_latest_version() -> anyhow::Result<String> {
    let version = fs::read_to_string(ferry_cache_dir()?.join(LATEST_VERSION_FILE))?;

    Ok(version.trim().to_string())
}

fn ferry_cache_dir() -> anyhow::Result<PathBuf> {
    let dir = dirs::cache_dir()
        .context("Could not find the cache directory")?
        .join("ferry");

    Ok(dir)
}

pub fn check_update_daily() -> anyhow::Result<()> {
    let cache_dir = ferry_cache_dir()?;
    fs::create_dir_all(&cache_dir)?;

    let guard = UpdateCheckGuard::new(cache_dir.join(LAST_CHECK_FILE), UPDATE_CHECK_INTERVAL);

    if guard.should_check()? {
        check_update(&cache_dir)?;
        guard.record_check()?;
    }

    Ok(())
}

fn check_update(cache_dir: &Path) -> anyhow::Result<()> {
    let update = self_update::backends::github::Update::configure()
        .repo_owner("AxelReviron")
        .repo_name("ferry")
        .bin_name("ferry")
        .current_version(self_update::cargo_crate_version!())
        .timeout(Duration::from_secs(2))
        .build()?;

    if let Some(release) = update.is_update_available()? {
        fs::write(cache_dir.join(LATEST_VERSION_FILE), release.version())?;
    }

    Ok(())
}
