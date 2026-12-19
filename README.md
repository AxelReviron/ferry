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
ferry new my-app            # create a new project (PostgreSQL by default)
ferry new my-app --db mysql # choose another database
ferry up                    # start the project
ferry down                  # stop the project
ferry --help
```

## Contributing

### Setup

Install Rust with [rustup](https://rustup.rs), then the tool used to review snapshot tests:

```sh
cargo install cargo-insta
```

### Running from source

```sh
cargo run -- --help
cargo run -- new my-app
```

### Checks

Run these before opening a pull request. The CI runs the same checks and must pass.

```sh
cargo fmt     # format the code
cargo lint    # Clippy, warnings are errors (alias defined in .cargo/config.toml)
cargo test    # unit and snapshot tests
```

### Templates and snapshot tests

The files the tool generates come from the templates in `src/templates/`, rendered with [MiniJinja](https://docs.rs/minijinja) and embedded in the binary at compile time.

Each generated file is covered by a snapshot test: the expected output is stored in `src/snapshots/`. When you change a template on purpose, `cargo test` fails and shows the difference. Review and accept the new output with:

```sh
cargo insta review
```

Commit the template and its updated snapshot together.

### Branches and commits

- Branch names: `<type>/<short-description>`, for example `feat/preflight-checks`.
- Commit messages follow [Conventional Commits](https://www.conventionalcommits.org): `feat:`, `fix:`, `docs:`, `test:`, `refactor:`, `ci:`, `build:`, `chore:`.
- Open a pull request against `main`. Direct pushes to `main` are not allowed.
