use cliclack::ProgressBar;

pub fn error(message: &str) {
    let _ = cliclack::outro_cancel(message);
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
