use std::process::Command;

fn command_succeeds(program: &str, args: &[&str]) -> bool {
    Command::new(program)
        .args(args)
        .output()
        .is_ok_and(|output| output.status.success())
}

pub fn is_docker_running() -> bool {
    command_succeeds("docker", &["info"])
}

pub fn is_docker_compose_installed() -> bool {
    command_succeeds("docker", &["compose", "version"])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn succeeds_when_program_exits_successfully() {
        assert!(command_succeeds("true", &[]));
    }

    #[test]
    fn fails_when_program_exits_with_an_error() {
        assert!(!command_succeeds("false", &[]));
    }

    #[test]
    fn fails_when_program_is_not_found() {
        assert!(!command_succeeds("this-program-does-not-exist", &[]));
    }
}
