use cliclack::ProgressBar;
use std::process;

pub fn fail(message: &str) -> ! {
    let _ = cliclack::log::error(message);
    process::exit(1)
}

pub fn warning(message: &str) {
    let _ = cliclack::log::warning(message);
}

pub fn with_spinner<T>(
    start: &str,
    done: &str,
    step: impl FnOnce(&ProgressBar) -> anyhow::Result<T>,
) -> anyhow::Result<T> {
    let spinner = cliclack::spinner();
    spinner.start(start);

    match step(&spinner) {
        Ok(value) => {
            spinner.stop(done);
            Ok(value)
        }
        Err(e) => {
            spinner.error("Failed");
            Err(e)
        }
    }
}
