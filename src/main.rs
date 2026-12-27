mod cli;
mod filesystem;
mod helper;
mod preflight;
mod template;

use crate::cli::{Cli, Command, Database};
use crate::filesystem::User;
use crate::template::TemplateFile;
use anyhow::Context;
use clap::{Parser, ValueEnum};
use cliclack::Select;
use console::style;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process;
use std::process::Stdio;
use std::time::{SystemTime, UNIX_EPOCH};
use std::{fs, io};

struct DockerVolume {
    name: &'static str,
    path: &'static str,
}

const CARGO_REGISTRY_VOLUME: DockerVolume = DockerVolume {
    name: "laravel-rust-cargo-registry",
    path: "/usr/local/cargo/registry",
};

const CARGO_BUILD_VOLUME: DockerVolume = DockerVolume {
    name: "laravel-rust-cargo-build",
    path: "/usr/local/cargo/build",
};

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
const TOOLS_IMG_NAME: &str = "ferry-tools";
const LARAVEL_CLI_VERSION: &str = "0.5.5";
const DB_USER: &str = "laravel";
const DB_PASSWORD: &str = "laravel";
const DB_NAME: &str = "laravel";
const VITE_HOST_SEARCH: &str = "host: 'localhost',";
const VITE_HOST_REPLACE: &str = "host: '0.0.0.0',\n        hmr: { host: 'localhost' },";
const ENV_DB_CONNECTION_SEARCH: &str = "DB_CONNECTION=postgres";
const ENV_DATABASE_URL_SEARCH: &str = "DATABASE_URL=postgres://postgres@127.0.0.1/laravel";
const CARGO_DB_FEATURE_SEARCH: &str = "database-postgres";
const DB_CONFIG_CONNECTION_SEARCH: &str = "\"postgres\",";
const DB_CONFIG_URL_SEARCH: &str = "\"postgres://postgres@127.0.0.1/laravel\"";

const BANNER: &str = r"
___________
\_   _____/_________________ ___.__.
 |    __)/ __ \_  __ \_  __ \   |  |
 |      \  ___/|  | \/|  | \/\___  |
 \___  / \___  \__|   |__|   / ____|
     \/      \/              \/

";

const fn rgb(r: u8, g: u8, b: u8) -> u8 {
    16 + 36 * r + 6 * g + b
}

const GRADIENTS: [[u8; 7]; 4] = [
    // yellow → dark red
    [
        rgb(5, 4, 0),
        rgb(5, 3, 0),
        rgb(5, 2, 0),
        rgb(5, 1, 0),
        rgb(5, 0, 0),
        rgb(4, 0, 0),
        rgb(3, 0, 0),
    ],
    // light green → dark green
    [
        rgb(3, 5, 0),
        rgb(2, 5, 0),
        rgb(1, 5, 0),
        rgb(0, 5, 0),
        rgb(0, 4, 0),
        rgb(0, 3, 0),
        rgb(0, 2, 0),
    ],
    // pink → purple
    [
        rgb(5, 0, 5),
        rgb(4, 0, 5),
        rgb(3, 0, 5),
        rgb(2, 0, 5),
        rgb(1, 0, 5),
        rgb(1, 0, 4),
        rgb(1, 0, 3),
    ],
    // pink → cyan
    [
        rgb(5, 0, 5),
        rgb(4, 1, 5),
        rgb(3, 2, 5),
        rgb(2, 3, 5),
        rgb(1, 4, 5),
        rgb(0, 5, 5),
        rgb(0, 4, 5),
    ],
];

fn main() {
    let cli = Cli::parse();

    if let Err(e) = run(cli) {
        helper::fail(&format!("{e:#}"));
    }
}

fn run(cli: Cli) -> anyhow::Result<()> {
    ensure_docker_is_ready()?;

    match cli.command {
        Command::New { name, db } => create_project(name, db),
        Command::Up => {
            // TODO: Get compose path from cmd arg
            // start_project();
            Ok(())
        }
        Command::Down => {
            // TODO: Get compose path from cmd arg
            stop_project();
            Ok(())
        }
    }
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

fn create_project(name: Option<String>, db: Option<Database>) -> anyhow::Result<()> {
    display_banner();
    let _ = cliclack::intro("Create a new Laravel Rust application");

    let (name, db) = get_app_specs(name, db)?;

    ensure_required_ports_are_available()?;

    let env = template::build_env();
    let user = filesystem::get_user()?;

    let ctx = template::build_context(&name, &db);
    let templates: Vec<TemplateFile> = template::render_templates(&env, &ctx);

    build_tools_img(&templates, &user).context("Could not build the tools image")?;

    for volume in [CARGO_REGISTRY_VOLUME.name, CARGO_BUILD_VOLUME.name] {
        create_volume(volume).with_context(|| format!("Could not create volume {volume}"))?;
    }

    if let Err(e) = scaffold_app(&name, &db, &user, templates) {
        let spinner = cliclack::spinner();
        spinner.start("Cleaning up...");

        match cleanup(&name) {
            Ok(()) => spinner.stop(format!("Removed the {name} directory")),
            Err(cleanup_error) => {
                spinner.error("Failed");
                helper::warning(&format!("{cleanup_error:#}"));
            }
        }

        return Err(e);
    }

    let _ = cliclack::outro(format!("App available at http://localhost:{APP_HTTP_PORT}"));

    Ok(())
}

fn scaffold_app(
    name: &str,
    db: &Database,
    user: &User,
    templates: Vec<TemplateFile>,
) -> anyhow::Result<()> {
    run_laravel_new(name, &CARGO_REGISTRY_VOLUME, &CARGO_BUILD_VOLUME)
        .context("Could not create the Laravel application")?;

    add_host_user_to_env(name, user).context("Could not update the .env file")?;

    configure_database(name, db).context("Could not configure the database")?;

    for template in templates {
        let path = Path::new(name).join(template.name);

        fs::write(&path, template.content)
            .with_context(|| format!("Could not write {}", path.display()))?;
    }

    let vite_config_path = Path::new(name).join("vite.config.ts");
    filesystem::replace_file_content(&vite_config_path, VITE_HOST_SEARCH, VITE_HOST_REPLACE)
        .context("Could not update vite.config.ts")?;

    start_project(name).context("Could not start app containers")?;

    execute_app_migrations(name).context("Could not execute app migrations")?;
    Ok(())
}

fn cleanup(name: &str) -> anyhow::Result<()> {
    if Path::new(name).join("compose.yml").exists() {
        let output = process::Command::new("docker")
            .args(["compose", "down", "-v"])
            .current_dir(name)
            .output()
            .context("Could not remove app containers and volumes")?;

        if !output.status.success() {
            anyhow::bail!(
                "Could not remove app containers and volumes: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
    }

    let app_path = Path::new(name);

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

fn get_app_specs(name: Option<String>, db: Option<Database>) -> io::Result<(String, Database)> {
    let name = match name {
        Some(name) => name,
        None => cliclack::input("What is your application name?")
            .placeholder("my-app")
            .validate(|input: &String| validate_app_name(input))
            .interact()?,
    };

    validate_app_name(&name).map_err(io::Error::other)?;

    if Path::new(&name).exists() {
        return Err(io::Error::other(format!(
            "A directory named {name} already exists"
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

fn build_tools_img(templates: &[TemplateFile], user: &User) -> io::Result<()> {
    let dockerfile = templates
        .iter()
        .find(|file| file.name == "Dockerfile")
        .expect("the Dockerfile template should exist");

    let spinner = cliclack::spinner();
    spinner.start("Creating tools image...");

    let mut child = process::Command::new("docker")
        .args([
            "build",
            "--build-arg",
            &format!("HOST_UID={}", user.uid),
            "--build-arg",
            &format!("HOST_GID={}", user.gid),
            "-t",
            TOOLS_IMG_NAME,
            "-",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    {
        let mut stdin = child.stdin.take().expect("stdin should be piped");
        stdin.write_all(dockerfile.content.as_bytes())?;
    }

    let output = child.wait_with_output()?;

    if !output.status.success() {
        spinner.error("Failed");
        return Err(io::Error::other(String::from_utf8_lossy(&output.stderr)));
    }

    spinner.stop("Tools image created");

    Ok(())
}

fn create_volume(volume_name: &str) -> io::Result<()> {
    let spinner = cliclack::spinner();
    spinner.start(format!("Creating {volume_name} volume..."));

    let output = process::Command::new("docker")
        .args(["volume", "create", volume_name])
        .output()?;

    if !output.status.success() {
        spinner.error("Failed");
        return Err(io::Error::other(String::from_utf8_lossy(&output.stderr)));
    }
    spinner.stop(format!("{volume_name} volume created"));

    Ok(())
}

fn run_laravel_new(
    name: &str,
    registry_volume: &DockerVolume,
    build_volume: &DockerVolume,
) -> io::Result<()> {
    let spinner = cliclack::spinner();
    spinner.start("Creating Laravel application...");

    let current_dir = filesystem::get_current_dir()?;
    let app_volume = format!("{}:/app", current_dir.display());

    let mut child = process::Command::new("docker")
        .args([
            "run",
            "--rm",
            "-v",
            app_volume.as_str(),
            "-v",
            &format!("{}:{}", registry_volume.name, registry_volume.path),
            "-v",
            &format!("{}:{}", build_volume.name, build_volume.path),
            "-w",
            "/app",
            TOOLS_IMG_NAME,
            "laravel",
            "new",
            name,
            "--rust",
        ])
        .stderr(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()?;

    let stderr = child.stderr.take().expect("stderr should be piped");
    let mut lines: Vec<String> = Vec::new();

    for line in BufReader::new(stderr).lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        spinner.set_message(&line);
        lines.push(line);
    }

    let output = child.wait()?;

    if !output.success() {
        spinner.error("Failed");
        return Err(io::Error::other(lines.join("\n")));
    }

    spinner.stop("Laravel application created");

    Ok(())
}

fn add_host_user_to_env(name: &str, user: &User) -> io::Result<()> {
    let env_path = Path::new(name).join(".env");
    let env_example_path = Path::new(name).join(".env.example");

    let uid = &user.uid;
    let gid = &user.gid;

    filesystem::append_to_file(&env_path, &format!("HOST_UID={uid}\nHOST_GID={gid}"))?;

    filesystem::append_to_file(
        &env_example_path,
        "# Your user and group ids (`id -u` and `id -g`)\nHOST_UID=\nHOST_GID=",
    )?;

    Ok(())
}

fn start_project(name: &str) -> io::Result<()> {
    let spinner = cliclack::spinner();
    spinner.start("Starting containers...");

    let output = process::Command::new("docker")
        .args(["compose", "up", "-d", "--build", "--wait"])
        .current_dir(name)
        .output()?;

    if !output.status.success() {
        spinner.error("Failed");
        return Err(io::Error::other(String::from_utf8_lossy(&output.stderr)));
    }
    spinner.stop("App containers started");

    Ok(())
}

fn execute_app_migrations(name: &str) -> io::Result<()> {
    let spinner = cliclack::spinner();
    spinner.start("Executing app migrations...");

    let output = process::Command::new("docker")
        .args([
            "compose",
            "exec",
            "-T",
            APP_SERVICE.name,
            "laravel",
            "migrate",
        ])
        .current_dir(name)
        .output()?;

    if !output.status.success() {
        spinner.error("Failed");
        return Err(io::Error::other(String::from_utf8_lossy(&output.stderr)));
    }
    spinner.stop("App migrations executed");

    Ok(())
}

fn stop_project() {
    println!("Down");
}

fn configure_database(name: &str, db: &Database) -> io::Result<()> {
    for file in [".env", ".env.example"] {
        let env_path = Path::new(name).join(file);

        filesystem::replace_file_content(
            &env_path,
            ENV_DB_CONNECTION_SEARCH,
            &format!("DB_CONNECTION={db}"),
        )?;
        filesystem::replace_file_content(
            &env_path,
            ENV_DATABASE_URL_SEARCH,
            &format!("DATABASE_URL={}", db.url()),
        )?;
    }

    let cargo_path = Path::new(name).join("Cargo.toml");

    filesystem::replace_file_content(&cargo_path, CARGO_DB_FEATURE_SEARCH, db.cargo_feature())?;

    let db_config_path = Path::new(name).join("src/config/database.rs");

    filesystem::replace_file_content(
        &db_config_path,
        DB_CONFIG_CONNECTION_SEARCH,
        &format!("\"{db}\","),
    )?;

    filesystem::replace_file_content(
        &db_config_path,
        DB_CONFIG_URL_SEARCH,
        &format!("\"{}\"", db.url()),
    )?;

    Ok(())
}

fn display_banner() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.subsec_nanos());

    let colors = GRADIENTS[nanos as usize % GRADIENTS.len()];

    for (index, line) in BANNER.lines().enumerate() {
        let color = colors[index % colors.len()];
        println!("{}", style(line).color256(color).bold());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::create_dir_all;
    use tempfile::tempdir;

    fn copy_fixtures(destination: &Path, files: &[&str]) {
        let root_path = Path::new(env!("CARGO_MANIFEST_DIR"));

        for &file in files {
            let parent = Path::new(file)
                .parent()
                .expect("a fixture path should have a parent");

            create_dir_all(destination.join(parent)).unwrap_or_else(|e| {
                panic!("should be able to create the parent dir of {file}: {e}")
            });

            fs::copy(
                root_path.join("tests/fixtures/skeleton").join(file),
                destination.join(file),
            )
            .unwrap_or_else(|e| panic!("should be able to copy fixture {file}: {e}"));
        }
    }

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

    #[test]
    fn it_configures_vite_config() {
        let fixture: &str = "vite.config.ts";
        let tmp_dir = tempdir().expect("should be able to create temp dir");
        let tmp_dir_path = tmp_dir.path();

        copy_fixtures(tmp_dir_path, &[fixture]);

        let fixture_path = tmp_dir_path.join(fixture);

        filesystem::replace_file_content(&fixture_path, VITE_HOST_SEARCH, VITE_HOST_REPLACE)
            .unwrap_or_else(|_| panic!("{VITE_HOST_SEARCH} should be found once in the fixture"));

        let fixture_replaced = fs::read_to_string(fixture_path)
            .unwrap_or_else(|_| panic!("should be able to read temp {fixture}"));

        insta::assert_snapshot!(format!("configured_{fixture}"), fixture_replaced);
    }

    #[test]
    fn it_configures_env_with_host_user_infos() {
        let fixtures: [&str; 2] = [".env", ".env.example"];
        let tmp_dir = tempdir().expect("should be able to create temp dir");
        let tmp_dir_path = tmp_dir.path();
        let tmp_dir_name = tmp_dir_path
            .to_str()
            .expect("path should be a valid unicode");

        let user = User {
            uid: "1000".to_string(),
            gid: "1000".to_string(),
        };

        copy_fixtures(tmp_dir_path, &fixtures);

        add_host_user_to_env(tmp_dir_name, &user)
            .expect("should be able to append values to fixture");

        for fixture in fixtures {
            let fixture_appended = fs::read_to_string(tmp_dir_path.join(fixture))
                .unwrap_or_else(|_| panic!("should be able to read temp {fixture}"));

            insta::assert_snapshot!(format!("host_user_{fixture}"), fixture_appended);
        }
    }

    #[test]
    fn it_configures_valid_db() {
        let fixtures_path: [&str; 4] = [
            "src/config/database.rs",
            ".env",
            ".env.example",
            "Cargo.toml",
        ];

        for db in Database::value_variants() {
            let tmp_dir = tempdir().expect("should be able to create temp dir");
            let tmp_dir_path = tmp_dir.path();

            for fixture in fixtures_path {
                copy_fixtures(tmp_dir_path, &[fixture]);
            }

            let tmp_dir_name = tmp_dir_path
                .to_str()
                .expect("path should be a valid unicode");

            configure_database(tmp_dir_name, db)
                .expect("should be able to replace fixtures values");

            for fixture in fixtures_path {
                let fixture_replaced = fs::read_to_string(tmp_dir_path.join(fixture))
                    .unwrap_or_else(|_| panic!("should be able to read temp {fixture}"));

                insta::assert_snapshot!(format!("{db}_{fixture}"), fixture_replaced);
            }
        }
    }
}
