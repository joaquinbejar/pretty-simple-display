# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0] - 2026-12-25

### Added
- Support for generic type parameters, lifetimes, const generics, and `where` clauses across all four derive macros (`DebugPretty`, `DisplayPretty`, `DebugSimple`, `DisplaySimple`).
- GitHub Actions CI workflow (`fmt`, `clippy`, `test`, `doc`) and weekly Dependabot configuration.
- Strict Cargo lint configuration (`unsafe_code = "forbid"`, `deny(unwrap_used, expect_used, panic)`).

### Changed
- Consolidated derive macro codegen into a single hygienic helper using fully qualified `::core::fmt` and `::serde_json` paths.
- Removed unnecessary `syn/full` feature to reduce proc-macro compile time.

## [0.1.1] - 2026-09-18

### Changed
- Updated dependencies to latest stable versions.

## [0.1.0] - 2025-07-01

### Added
- Initial release with `DebugPretty`, `DisplayPretty`, `DebugSimple`, and `DisplaySimple` derive macros.
