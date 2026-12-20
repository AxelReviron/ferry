# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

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
