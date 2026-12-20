# Ferry

A command-line tool that creates and runs [Laravel for Rust](https://laravel.com/rust/docs) applications inside Docker, in the spirit of Laravel Sail.

The tool generates a ready-to-use `Dockerfile` and `compose.yaml`, with database, persistent volumes and cached Cargo builds.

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

```sh
ferry new my-app            # create a new project
ferry new my-app --db mysql # choose another database
ferry up                    # start the project (coming soon)
ferry down                  # stop the project (coming soon)
ferry --help
```
