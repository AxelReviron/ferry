mod cli;
mod preflight;

use crate::cli::{Cli, Command, Database};
use clap::Parser;
use std::process;

struct Service {
    name: String,
    port: u16,
}

fn main() {
    let cli = Cli::parse();

    ensure_docker_is_ready();

    match cli.command {
        Command::New { name, db } => {
            create_project(&name, &db);
        }
        Command::Up => {
            start_project();
        }
        Command::Down => {
            stop_project();
        }
    }
}

fn ensure_docker_is_ready() {
    if !preflight::is_docker_running() {
        eprintln!("Docker is not installed or not running");
        process::exit(1)
    }

    if !preflight::is_docker_compose_installed() {
        eprintln!("Docker compose v2 is not installed");
        process::exit(1)
    }
}

fn create_project(name: &str, db: &Database) {
    println!("Create app {name}, with {db} as database");
}

fn start_project() {
    let services: Vec<Service> = vec![
        Service {
            name: "app".to_string(),
            port: 8000,
        },
        Service {
            name: "db".to_string(),
            port: 5432,
        },
    ];

    for service in services {
        match preflight::is_required_port_available(service.port) {
            Ok(true) => (),
            Ok(false) => {
                eprintln!(
                    "{} requires port {} which is already in use",
                    service.name, service.port
                );
                process::exit(1)
            }
            Err(e) => {
                eprintln!(
                    "Warning: Could not check port {} for {}: {}",
                    service.port, service.name, e
                );
            }
        }
    }

    println!("Up");
}

fn stop_project() {
    println!("Down");
}
