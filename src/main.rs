mod cli;
mod preflight;
mod template;

use crate::cli::{Cli, Command, Database};
use crate::template::TemplateFile;
use clap::{Parser, ValueEnum};
use cliclack::Select;
use minijinja::context;
use std::fs;
use std::path::Path;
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
            create_project(name, db);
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

fn create_project(name: Option<String>, db: Option<Database>) {
    let (name, db) = get_app_specs(name, db);

    let env = template::build_env();

    // Temporary, need to call `laravel new` in order to create app dir
    if let Err(e) = fs::create_dir(&name) {
        eprintln!("Could not create directory {name}: {e}");
        process::exit(1)
    }

    // TODO: build the tools image from the embedded Dockerfile
    // TODO: run `laravel new` in a throwaway container (replaces create_dir)

    let ctx = context! {
        app_name => &name,
    };

    let templates: Vec<TemplateFile> = template::render_templates(&env, &ctx);

    for template in templates {
        let path = Path::new(&name).join(template.name);

        if let Err(e) = fs::write(&path, template.content) {
            eprintln!("Could not write {}: {}", path.display(), e);
            process::exit(1)
        }
    }

    println!("Create app {name}, with {db} as database");

    // TODO: add the `server` section to vite.config.ts
    // TODO: docker compose up -d, then laravel migrate
}

fn get_app_specs(name: Option<String>, db: Option<Database>) -> (String, Database) {
    let name: String = name.unwrap_or_else(|| {
        cliclack::input("What is your application name?")
            .placeholder("my-app")
            .validate(|input: &String| validate_app_name(input))
            .interact()
            .unwrap_or_else(|e| {
                eprintln!("Could not get app name: {e}");
                process::exit(1)
            })
    });

    if let Err(message) = validate_app_name(&name) {
        eprintln!("{message}");
        process::exit(1)
    }

    if Path::new(&name).exists() {
        eprintln!("A directory named {name} already exists");
        process::exit(1)
    }

    let db: Database = db.unwrap_or_else(|| {
        let mut select: Select<Database> = cliclack::select("Which database do you want to use?")
            .initial_value(Database::Postgres);
        for variant in Database::value_variants() {
            select = select.item(variant.clone(), variant.to_string(), "");
        }

        select.interact().unwrap_or_else(|e| {
            eprintln!("Could not get database: {e}");
            process::exit(1)
        })
    });

    (name, db)
}

fn validate_app_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err("The application name is required".to_string());
    }

    if !name
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
    {
        return Err("The application name must start with a lowercase letter or a digit".to_string());
    }

    if !name
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
    {
        return Err("The application name can only contain lowercase letters, digits, - and _".to_string());
    }

    Ok(())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_does_not_accept_invalid_app_name() {
        for name in [
            "", "App", "aPP", "-app", "_app", "my app", "../test", "my.app", "my/app",
        ] {
            assert!(
                validate_app_name(name).is_err(),
                "{name:?} should be rejected"
            );
        }
    }

    #[test]
    fn it_accepts_valid_app_name() {
        for name in ["app", "my_app", "my-app", "1app", "1_app"] {
            assert!(
                validate_app_name(name).is_ok(),
                "{name:?} should be accepted"
            );
        }
    }

}