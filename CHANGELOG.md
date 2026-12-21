# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.3](https://github.com/AxelReviron/ferry/compare/v0.1.2...v0.1.3) - 2026-12-21

### Other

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
