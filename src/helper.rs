use std::process;

pub fn fail(message: &str) -> ! {
    let _ = cliclack::log::error(message);
    process::exit(1)
}

pub fn warning(message: &str) {
    let _ = cliclack::log::warning(message);
}
