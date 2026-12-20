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
