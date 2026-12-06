use std::io;
use std::io::ErrorKind;
use std::net::TcpListener;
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

pub fn is_required_port_available(port: u16) -> Result<bool, io::Error> {
    let address = create_address(port);

    match TcpListener::bind(address) {
        Ok(_) => Ok(true),
        Err(e) => match e.kind() {
            ErrorKind::AddrInUse => Ok(false),
            _ => Err(e),
        },
    }
}

fn create_address(port: u16) -> String {
    format!("0.0.0.0:{port}")
}

#[cfg(test)]
#[serial_test::serial]
mod tests {
    use super::*;
    use std::assert_matches;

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

    fn reserve_free_port() -> (TcpListener, u16) {
        let address = create_address(0);
        let listener = TcpListener::bind(address).expect("system should assign a free port");
        let port = listener
            .local_addr()
            .expect("a bound listener should have a local address")
            .port();

        (listener, port)
    }

    #[test]
    fn reports_port_as_in_use_until_released() {
        let (listener, port) = reserve_free_port();

        // can't bind port already in use
        assert_matches!(is_required_port_available(port), Ok(false));

        // can bind free port
        drop(listener);
        assert_matches!(is_required_port_available(port), Ok(true));
    }
}
