# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.6.0](https://github.com/AxelReviron/ferry/compare/v0.5.0...v0.6.0) - 2027-01-02

### Added

- add self-update command ([553a6da](https://github.com/AxelReviron/ferry/commit/553a6daec033965d42e0493257820ad34f009843))
- notify when a newer ferry release is available ([3578496](https://github.com/AxelReviron/ferry/commit/357849698dc54c0c091abaf44e3567935a6df320))

### Other

- add badges ([6f22854](https://github.com/AxelReviron/ferry/commit/6f22854d30acbee22837e7ef3a5e3e24d626092a))
- adjust banner style ([d791296](https://github.com/AxelReviron/ferry/commit/d791296d029a6a26cd85886c6eaf9dbd0618cef8))

## [0.5.0](https://github.com/AxelReviron/ferry/compare/v0.4.0...v0.5.0) - 2027-01-01

### Added

- add --volumes option to down cmd to remove the app volumes ([fb86c01](https://github.com/AxelReviron/ferry/commit/fb86c016d9cb5c9b183eb1bcf6f9fdc769d37e4a))
- add compose command to relay arguments to docker compose ([447042f](https://github.com/AxelReviron/ferry/commit/447042f5ac3a4418e845300a23d0b38ffac3cf4a))

### Fixed

- show the absolute path when no compose.yml is found ([4a36c46](https://github.com/AxelReviron/ferry/commit/4a36c46bcbaa18dc8941cdceab9091067115ece3))
- open and close the cliclack frame in up, down and on errors ([b63dc24](https://github.com/AxelReviron/ferry/commit/b63dc24264e55f6b75bbdf50390573b5d9bcdf87))

### Other

- explain relayed commands in ferry --help ([6a9c883](https://github.com/AxelReviron/ferry/commit/6a9c88358f01e595a7f3fa0f8d33733d37035128))

## [0.4.0](https://github.com/AxelReviron/ferry/compare/v0.3.0...v0.4.0) - 2026-12-31

### Added

- relay unknown commands to the app container ([a310d0e](https://github.com/AxelReviron/ferry/commit/a310d0e42e4c2ac211cac58d5bdf852f3d2f9baf))

## [0.3.0](https://github.com/AxelReviron/ferry/compare/v0.2.1...v0.3.0) - 2026-12-31

### Added

- add up and down commands, and a -C option to target an app directory ([7f8577d](https://github.com/AxelReviron/ferry/commit/7f8577d1f638e738f52f052cf39e679b2a71b76a))

## [0.2.1](https://github.com/AxelReviron/ferry/compare/v0.2.0...v0.2.1) - 2026-12-30

### Other

- deps(github): bump Action release for release-plz/action from ... ([c25928a](https://github.com/AxelReviron/ferry/commit/c25928aa14620a8e8e2bd11510f8bb6967071063))
- deps(github): bump Action release for release-plz/action from ... ([c545ed0](https://github.com/AxelReviron/ferry/commit/c545ed0b728953afb060a7802f45b6bfa1e47689))
- deps(docker): bump Rust image to 1.101 ([89d1ae1](https://github.com/AxelReviron/ferry/commit/89d1ae16ca01386bef177aaaab664de17009c3a4))
- stop building macOS binaries ([919bfe2](https://github.com/AxelReviron/ferry/commit/919bfe25bb37329991ed1449df0dc86bda549d1d))

## [0.2.0](https://github.com/AxelReviron/ferry/compare/v0.1.2...v0.2.0) - 2026-12-29

### Added

- clean up app directory and containers when ferry new fails ([a873c65](https://github.com/AxelReviron/ferry/commit/a873c6518e6bb3889b4a7c4907d66bc73f5c9c93))

### Other

- move skeleton configuration to its own module ([797dedb](https://github.com/AxelReviron/ferry/commit/797dedb7681fe41070cb8fb92fccb0b801e271aa))
- split autodiscovery into cargo and GitHub Actions manifests ([5c914d5](https://github.com/AxelReviron/ferry/commit/5c914d57bdb2f092feefbf9eba6d3b477524615a))
- move the banner to its own module ([35d437c](https://github.com/AxelReviron/ferry/commit/35d437c251ce78042839f419eedcdcf4af0fa6fc))
- move container commands to a module and handle spinners in the caller ([0c4ddcf](https://github.com/AxelReviron/ferry/commit/0c4ddcf79b90a49eaee61de995c43830f2345bb2))
- propagate errors to main with anyhow context ([9e333cc](https://github.com/AxelReviron/ferry/commit/9e333ccc1464c7aa9d713e92511f7963e5844e47))
- return errors instead of exiting the process ([b5c3251](https://github.com/AxelReviron/ferry/commit/b5c325123f88fc6499299f2daab601493958b05c))
- track laravel cli version with updatecli ([610007b](https://github.com/AxelReviron/ferry/commit/610007b530af21f0ad56e1ae947b8a800bab04de))
- remove the default database claim from the readme ([e1253f9](https://github.com/AxelReviron/ferry/commit/e1253f9b97ddf7f242b15823ff420d6f78b088a5))
- move contributing guide to CONTRIBUTING.md ([41d9450](https://github.com/AxelReviron/ferry/commit/41d9450df493f595966788444b54091ae7558d4b))

## [0.1.2](https://github.com/AxelReviron/ferry/compare/v0.1.1...v0.1.2) - 2026-12-20

### Other

- deps(docker): bump Rust image to 1.100 ([2d5567d](https://github.com/AxelReviron/ferry/commit/2d5567da2a3cedf6a7d6b13f1199cc55ff5de066))
- strip tag suffix from docker image versions ([b5803f7](https://github.com/AxelReviron/ferry/commit/b5803f7adafdcd89304a0f54616069a26b5632d3))
- track docker base images with updatecli (closes #17) ([7ad7d1a](https://github.com/AxelReviron/ferry/commit/7ad7d1a76972d3b8502ee40b4552b55f13acc8a2))
- replace tracked versions with placeholders in template snapshots ([3d99a5a](https://github.com/AxelReviron/ferry/commit/3d99a5a591e3435be9127aa1136d690dcaadc16f))
- automate dependency updates with updatecli (closes #10) ([c66c602](https://github.com/AxelReviron/ferry/commit/c66c602fab6c27f498101081750a62c69a8b8806))
- pin github actions to commit shas ([364b4c2](https://github.com/AxelReviron/ferry/commit/364b4c2cb1ad5d4428e8256200887d6efaf8f83d))
- add updatecli manifest for cargo and github actions ([41158cc](https://github.com/AxelReviron/ferry/commit/41158cca5b1d20f635079dfabb3a24a19bb5b7d2))
- update issue templates ([090f677](https://github.com/AxelReviron/ferry/commit/090f677ece0959d25ee065ce8b246d085a49137b))

## [0.1.1](https://github.com/AxelReviron/ferry/compare/v0.1.0...v0.1.1) - 2026-12-20

### Fixed

- create a named user in the app container (closes #11) ([a2ffd4e](https://github.com/AxelReviron/ferry/commit/a2ffd4e755dcf79e914354833be8619bb04bfc32))

### Other

- *(release)* add commit links to the changelog ([7899f57](https://github.com/AxelReviron/ferry/commit/7899f578324796f6481d12d5c5d8465710189b28))

## [0.1.0](https://github.com/AxelReviron/ferry/releases/tag/v0.1.0) - 2026-12-19

### Added

- use corresponding db template
- start project after creation and execute laravel migrations
- replace server directives in vite config
- run containers as the host user
- share the cargo build cache across projects and fix laravel cli version
- create laravel application
- build tools image
- ask user for app specs
- add readme
- render compose and dockerfile from embedded templates
- check if required ports are available
- ensure docker is ready
- *(cli)* add new, up and down subcommands

### Fixed

- use a valid duration for the app healthcheck start_period
- app healthcheck doesn't wait enough if user need to pull db image

### Other

- add release-plz workflow with GitHub App token
- set up dist to build release artifacts
- Add MIT License to the project
- rename project to ferry
- it configure valid vite config and env files
- check append and replace file
- tool configure valid db
- update readme
- *(preflight)* remove flaky port release assertion
- add lint alias
- add check job (lint, format and tests)
- add missing infos and lint rules
- Initial commit
