# Contributing

Thanks for your interest in monodrive key!

## Ground rules

- The app must keep working on **both Linux and Windows**. Platform-specific code goes behind
  `cfg(...)` in `src/platform.rs` (or a similar module) with an implementation for each platform.
- Keep it small: the app is meant to start fast and stay out of the way.
- Never log, print or persist decrypted secrets or the PIN.

## Development

```sh
cargo run              # debug build (dependencies are optimized, see Cargo.toml)
cargo test
cargo fmt
cargo clippy --all-targets -- -D warnings
```

CI runs `fmt`, `clippy` and `test` on Linux and Windows for every push and pull request.

## Commits

Use [Conventional Commits](https://www.conventionalcommits.org/) style messages, e.g.
`feat(ui): add entry sorting` or `fix(crypto): ...`. They make release notes easy to read.

User-visible changes should also get a line under `## [Unreleased]` in [CHANGELOG.md](CHANGELOG.md).

## Pull requests

1. Fork and create a branch from `main`.
2. Make your change, with tests where it makes sense.
3. Make sure `cargo fmt --check`, `cargo clippy` and `cargo test` pass.
4. Open a pull request describing what changed and why.

Security issues: see [SECURITY.md](SECURITY.md) instead of opening a pull request or issue.
