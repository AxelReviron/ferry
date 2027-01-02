# Ferry

[![CI](https://github.com/AxelReviron/ferry/actions/workflows/ci.yml/badge.svg)](https://github.com/AxelReviron/ferry/actions/workflows/ci.yml)
[![Latest release](https://img.shields.io/github/v/release/AxelReviron/ferry)](https://github.com/AxelReviron/ferry/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

A command-line tool that creates and runs [Laravel for Rust](https://laravel.com/rust/docs) applications inside Docker, in the spirit of Laravel Sail.

The tool generates a ready-to-use `Dockerfile` and `compose.yml`, with database, persistent volumes and cached Cargo builds.

## Installation

### Requirements

- [Docker](https://docs.docker.com/get-docker/) with Docker Compose v2
- Linux, Windows with WSL 2, or macOS

Ferry runs everything in containers: you don't need Rust, Node.js or a database installed on your machine.

### Install

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/AxelReviron/ferry/releases/latest/download/ferry-installer.sh | sh
```

## Usage

Commands run in the current directory:

```sh
ferry new my-app            # create a new project
ferry new my-app --db mysql # choose another database
ferry up                    # start the project
ferry down                  # stop the project (volumes are kept)
ferry self-update           # install the latest release
ferry --help
```

To run a command in another directory, pass `-C <path>` before it:

```sh
ferry -C ~/projects new my-app # create the app in ~/projects/my-app
ferry -C ~/projects/my-app up  # start an app from anywhere
```

Any other command runs inside the app container:

```sh
ferry laravel migrate # run a Laravel command
```

`ferry compose` passes its arguments to Docker Compose, run from the app directory:

```sh
ferry compose logs -f # follow the logs
```

## Installation on macOS

Prebuilt binaries are only provided for Linux. On macOS, build ferry from source.

### Requirements

- [Rust](https://www.rust-lang.org/tools/install) (stable toolchain, installed with `rustup`)
- Docker with Docker Compose v2

### Build and install

```sh
cargo install --git https://github.com/AxelReviron/ferry --locked
```

To install a specific version, add its tag:

```sh
cargo install --git https://github.com/AxelReviron/ferry --tag v0.2.0 --locked
```

The `ferry` binary is installed in `~/.cargo/bin`. Make sure this directory is in your `PATH`.