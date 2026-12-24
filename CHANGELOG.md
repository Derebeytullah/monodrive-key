# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-24

### Added

- PIN setup and unlock screens with increasing delay after wrong attempts.
- Argon2id key derivation and XChaCha20-Poly1305 encryption of passwords and notes.
- SQLite vault with named entries (name, username, password, notes).
- Search, add, edit and delete entries.
- Password generator.
- Clipboard copy with automatic clearing after 30 seconds; timed password reveal.
- Bottom-right window placement and single-instance toggle on Linux and Windows.
- Version label on the lock screen.

[Unreleased]: ../../compare/v0.1.0...HEAD
[0.1.0]: ../../releases/tag/v0.1.0
