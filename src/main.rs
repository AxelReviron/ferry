mod banner;
mod cli;
mod containers;
mod filesystem;
mod helper;
mod preflight;
mod skeleton;
mod template;
mod updater;

use crate::cli::{Cli, Command, Database};
use crate::filesystem::User;
use crate::template::TemplateFile;
use anyhow::Context;
use clap::{Parser, ValueEnum};
use cliclack::Select;
use std::path::Path;
use std::process::{ExitCode, ExitStatus};
use std::{fs, io, thread};

struct Service {
    name: &'static str,
    ports: &'static [u16],
}

const APP_HTTP_PORT: u16 = 8000;
const VITE_PORT: u16 = 5173;
const APP_SERVICE: Service = Service {
    name: "app",
    ports: &[APP_HTTP_PORT, VITE_PORT],
};
const LARAVEL_CLI_VERSION: &str = "0.5.5";
const DB_USER: &str = "laravel";
const DB_PASSWORD: &str = "laravel";
const DB_NAME: &str = "laravel";

fn main() -> ExitCode {
    updater::notify_if_update_available();

    thread::spawn(|| {
        let _ = updater::check_update_daily();
    });

    let cli = Cli::parse();

    run(cli).unwrap_or_else(|e| {
        helper::error(&format!("{e:#}"));
        ExitCode::FAILURE
    })
}

fn run(cli: Cli) -> anyhow::Result<ExitCode> {
    ensure_docker_is_ready()?;

    match cli.command {
        Command::New { name, db } => {
            create_project(&cli.path, name, db)?;
            Ok(ExitCode::SUCCESS)
        }
        Command::Up => {
            cliclack::intro("Start app")?;

            ensure_project_dir_is_valid(&cli.path)?;

            helper::with_spinner("Starting containers...", "App containers started", |_| {
                containers::start_containers(&cli.path).context("Could not start app containers")
            })?;

            cliclack::outro(format!("App available at http://localhost:{APP_HTTP_PORT}"))?;

            Ok(ExitCode::SUCCESS)
        }
        Command::Down { volumes } => {
            cliclack::intro("Stop app")?;

            ensure_project_dir_is_valid(&cli.path)?;

            let success_msg = if volumes {
                "App containers stopped (volumes removed)"
            } else {
                "App containers stopped"
            };

            helper::with_spinner("Stopping containers...", success_msg, |_| {
                containers::stop_containers(&cli.path, volumes)
                    .context("Could not stop app containers")
            })?;

            cliclack::outro("Run ferry up to start it again")?;

            Ok(ExitCode::SUCCESS)
        }
        Command::Compose { args } => {
            ensure_project_dir_is_valid(&cli.path)?;

            let status = containers::relay_cmd_to_compose(&cli.path, &args)
                .context("Could not relay the command to docker compose")?;

            Ok(exit_code_from(status))
        }
        Command::SelfUpdate => {
            cliclack::intro("Update ferry")?;

            let installed_version = helper::with_spinner(
                "Looking for the latest release...",
                "Release check done",
                |_| updater::update(),
            )?;

            let message = match installed_version {
                Some(version) => format!("Ferry updated to {version}"),
                None => "Ferry is already up to date".to_string(),
            };

            cliclack::outro(message)?;

            Ok(ExitCode::SUCCESS)
        }
        Command::External(cmd) => {
            ensure_project_dir_is_valid(&cli.path)?;

            let status = containers::relay_cmd_to_container(&cli.path, &cmd)
                .context("Could not relay the command to the app container")?;

            Ok(exit_code_from(status))
        }
    }
}

fn exit_code_from(status: ExitStatus) -> ExitCode {
    match status.code() {
        Some(code) => ExitCode::from(u8::try_from(code).unwrap_or(1)),
        None => ExitCode::FAILURE,
    }
}

fn ensure_project_dir_is_valid(path: &Path) -> anyhow::Result<()> {
    let compose_path = path.join(containers::COMPOSE_FILE);

    if !compose_path.exists() {
        let shown_path = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());

        anyhow::bail!(
            "No {} found in {}. Run this command from your app directory, or pass it with -C <path>.",
            containers::COMPOSE_FILE,
            shown_path.display()
        );
    }

    Ok(())
}

fn ensure_docker_is_ready() -> io::Result<()> {
    if !preflight::is_docker_running() {
        return Err(io::Error::other("Docker is not installed or not running"));
    }

    if !preflight::is_docker_compose_installed() {
        return Err(io::Error::other("Docker compose v2 is not installed"));
    }

    Ok(())
}

fn create_project(
    base_dir: &Path,
    name: Option<String>,
    db: Option<Database>,
) -> anyhow::Result<()> {
    banner::display_banner();
    let _ = cliclack::intro("Create a new Laravel Rust application");

    let (name, db) = get_app_specs(base_dir, name, db)?;

    let app_path = base_dir.join(&name);

    ensure_required_ports_are_available()?;

    let env = template::build_env();
    let user = filesystem::get_user()?;

    let ctx = template::build_context(&name, &db);
    let templates: Vec<TemplateFile> = template::render_templates(&env, &ctx);

    helper::with_spinner("Creating tools image...", "Tools image created", |_| {
        containers::build_tools_img(&templates, &user).context("Could not build the tools image")
    })?;

    for volume in [
        containers::CARGO_REGISTRY_VOLUME.name,
        containers::CARGO_BUILD_VOLUME.name,
    ] {
        helper::with_spinner(
            &format!("Creating {volume} volume..."),
            &format!("{volume} volume created"),
            |_| {
                containers::create_volume(volume)
                    .with_context(|| format!("Could not create volume {volume}"))
            },
        )?;
    }

    if let Err(e) = scaffold_app(base_dir, &app_path, &name, &db, &user, templates) {
        if let Err(cleanup_error) = helper::with_spinner(
            "Cleaning up...",
            &format!("Removed the {} directory", app_path.display()),
            |_| cleanup(&app_path),
        ) {
            helper::warning(&format!("{cleanup_error:#}"));
        }

        return Err(e);
    }

    let _ = cliclack::outro(format!("App available at http://localhost:{APP_HTTP_PORT}"));

    Ok(())
}

fn scaffold_app(
    base_dir: &Path,
    app_path: &Path,
    name: &str,
    db: &Database,
    user: &User,
    templates: Vec<TemplateFile>,
) -> anyhow::Result<()> {
    helper::with_spinner(
        "Creating Laravel application...",
        "Laravel application created",
        |spinner| {
            containers::run_laravel_new(base_dir, name, |line| spinner.set_message(line))
                .context("Could not create the Laravel application")
        },
    )?;

    skeleton::add_host_user_to_env(app_path, user).context("Could not update the .env file")?;

    skeleton::configure_database(app_path, db).context("Could not configure the database")?;

    for template in templates {
        let path = app_path.join(template.name);

        fs::write(&path, template.content)
            .with_context(|| format!("Could not write {}", path.display()))?;
    }

    skeleton::configure_vite(app_path).context("Could not update vite.config.ts")?;

    helper::with_spinner("Starting containers...", "App containers started", |_| {
        containers::start_containers(app_path).context("Could not start app containers")
    })?;

    helper::with_spinner(
        "Executing app migrations...",
        "App migrations executed",
        |_| containers::run_migrations(app_path).context("Could not execute app migrations"),
    )?;

    Ok(())
}

fn cleanup(app_path: &Path) -> anyhow::Result<()> {
    if app_path.join(containers::COMPOSE_FILE).exists() {
        containers::stop_containers(app_path, true)
            .context("Could not remove app containers and volumes")?;
    }

    if app_path.exists() {
        fs::remove_dir_all(app_path).context("Could not remove app dir")?;
    }

    Ok(())
}

fn ensure_required_ports_are_available() -> io::Result<()> {
    // TODO: Ask user if he want to stop container already using port ?
    for &port in APP_SERVICE.ports {
        match preflight::is_required_port_available(port) {
            Ok(true) => (),
            Ok(false) => {
                return Err(io::Error::other(format!(
                    "{} requires port {} which is already in use",
                    APP_SERVICE.name, port
                )));
            }
            Err(e) => helper::warning(&format!(
                "Could not check port {} for {}: {}",
                port, APP_SERVICE.name, e
            )),
        }
    }

    Ok(())
}

fn get_app_specs(
    base_dir: &Path,
    name: Option<String>,
    db: Option<Database>,
) -> io::Result<(String, Database)> {
    if !base_dir.is_dir() {
        return Err(io::Error::other(format!(
            "{} does not exist or is not a directory",
            base_dir.display()
        )));
    }

    let name = match name {
        Some(name) => name,
        None => cliclack::input("What is your application name?")
            .placeholder("my-app")
            .validate(|input: &String| validate_app_name(input))
            .interact()?,
    };

    validate_app_name(&name).map_err(io::Error::other)?;

    let app_path = base_dir.join(&name);

    if app_path.exists() {
        return Err(io::Error::other(format!(
            "A directory named {} already exists",
            app_path.display()
        )));
    }

    let db = if let Some(db) = db {
        db
    } else {
        let mut select: Select<Database> = cliclack::select("Which database do you want to use?")
            .initial_value(Database::Postgres);
        for variant in Database::value_variants() {
            select = select.item(variant.clone(), variant.to_string(), "");
        }
        select.interact()?
    };

    Ok((name, db))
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
        return Err(
            "The application name must start with a lowercase letter or a digit".to_string(),
        );
    }

    if !name
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
    {
        return Err(
            "The application name can only contain lowercase letters, digits, - and _".to_string(),
        );
    }

    Ok(())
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
