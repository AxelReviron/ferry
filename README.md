# Laravel Rust Starter Kit

A command-line tool that creates and runs [Laravel for Rust](https://laravel.com/rust/docs) applications entirely inside Docker, in the spirit of Laravel Sail.

The only requirement on your machine is Docker: no Rust toolchain, Node.js or database server to install. The tool generates a ready-to-use `Dockerfile` and `compose.yaml`, with a PostgreSQL database, persistent volumes and cached Cargo builds.

> **Status:** early development. Not released yet. Laravel for Rust itself is in beta, so its APIs may change.

## Usage

```sh
laravel-rust-starter-kit new my-app            # create a new project (PostgreSQL by default)
laravel-rust-starter-kit new my-app --db mysql # choose another database
laravel-rust-starter-kit up                    # start the project
laravel-rust-starter-kit down                  # stop the project
laravel-rust-starter-kit --help
```

## Requirements

- [Docker Engine](https://docs.docker.com/engine/install/) with the [Compose v2 plugin](https://docs.docker.com/compose/install/)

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
