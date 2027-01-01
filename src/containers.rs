use crate::APP_SERVICE;
use crate::filesystem::User;
use crate::template::TemplateFile;
use std::ffi::OsString;
use std::fs::canonicalize;
use std::io::{BufRead, BufReader, IsTerminal, Write};
use std::path::Path;
use std::process::{ExitStatus, Stdio};
use std::{io, process};

pub struct DockerVolume {
    pub(crate) name: &'static str,
    pub(crate) path: &'static str,
}

pub const CARGO_REGISTRY_VOLUME: DockerVolume = DockerVolume {
    name: "laravel-rust-cargo-registry",
    path: "/usr/local/cargo/registry",
};

pub const CARGO_BUILD_VOLUME: DockerVolume = DockerVolume {
    name: "laravel-rust-cargo-build",
    path: "/usr/local/cargo/build",
};

const TOOLS_IMG_NAME: &str = "ferry-tools";

pub(crate) const COMPOSE_FILE: &str = "compose.yml";

pub fn relay_cmd_to_compose(path: &Path, args: &[OsString]) -> io::Result<ExitStatus> {
    process::Command::new("docker")
        .arg("compose")
        .args(args)
        .current_dir(path)
        .status()
}

pub fn relay_cmd_to_container(path: &Path, cmd: &[OsString]) -> io::Result<ExitStatus> {
    let mut command = process::Command::new("docker");
    command.args(["compose", "exec"]);

    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        command.arg("-T");
    }

    command
        .arg(APP_SERVICE.name)
        .args(cmd)
        .current_dir(path)
        .status()
}

fn ensure_cmd_success(output: &process::Output) -> io::Result<()> {
    if !output.status.success() {
        return Err(io::Error::other(String::from_utf8_lossy(&output.stderr)));
    }

    Ok(())
}

pub fn build_tools_img(templates: &[TemplateFile], user: &User) -> io::Result<()> {
    let dockerfile = templates
        .iter()
        .find(|file| file.name == "Dockerfile")
        .expect("the Dockerfile template should exist");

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

    ensure_cmd_success(&output)
}

pub fn create_volume(volume_name: &str) -> io::Result<()> {
    let output = process::Command::new("docker")
        .args(["volume", "create", volume_name])
        .output()?;

    ensure_cmd_success(&output)
}

pub fn run_laravel_new(
    base_dir: &Path,
    name: &str,
    mut on_line: impl FnMut(&str),
) -> io::Result<()> {
    let absolute_path = canonicalize(base_dir)?;
    let app_volume = format!("{}:/app", absolute_path.display());

    let mut child = process::Command::new("docker")
        .args([
            "run",
            "--rm",
            "-v",
            &app_volume,
            "-v",
            &format!(
                "{}:{}",
                CARGO_REGISTRY_VOLUME.name, CARGO_REGISTRY_VOLUME.path
            ),
            "-v",
            &format!("{}:{}", CARGO_BUILD_VOLUME.name, CARGO_BUILD_VOLUME.path),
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
        on_line(&line);
        lines.push(line);
    }

    let output = child.wait()?;

    if !output.success() {
        return Err(io::Error::other(lines.join("\n")));
    }

    Ok(())
}

pub fn start_containers(path: &Path) -> io::Result<()> {
    let output = process::Command::new("docker")
        .args(["compose", "up", "-d", "--build", "--wait"])
        .current_dir(path)
        .output()?;

    ensure_cmd_success(&output)
}

pub fn run_migrations(path: &Path) -> io::Result<()> {
    let output = process::Command::new("docker")
        .args([
            "compose",
            "exec",
            "-T",
            APP_SERVICE.name,
            "laravel",
            "migrate",
        ])
        .current_dir(path)
        .output()?;

    ensure_cmd_success(&output)
}

pub fn remove_containers_and_volumes(path: &Path) -> io::Result<()> {
    let output = process::Command::new("docker")
        .args(["compose", "down", "-v"])
        .current_dir(path)
        .output()?;

    ensure_cmd_success(&output)
}

pub fn stop_containers(path: &Path) -> io::Result<()> {
    let output = process::Command::new("docker")
        .args(["compose", "down"])
        .current_dir(path)
        .output()?;

    ensure_cmd_success(&output)
}
