# Releasing

Versions follow [Semantic Versioning](https://semver.org/): `MAJOR.MINOR.PATCH`.
The single source of truth is `version` in `Cargo.toml`; a release is a git tag `v<version>`.

Pushing such a tag runs [`.github/workflows/release.yml`](.github/workflows/release.yml), which:

1. checks that the tag matches the version in `Cargo.toml`,
2. runs the tests and builds release binaries for Linux x86_64 and Windows x86_64,
3. creates a GitHub Release with the archives, a `SHA256SUMS.txt` file and the matching
   section of `CHANGELOG.md` as release notes.

## Steps

1. Pick the new version (e.g. `0.2.0`).
2. Set `version = "0.2.0"` in `Cargo.toml` and run `cargo check` so `Cargo.lock` is updated.
3. In `CHANGELOG.md`, rename `## [Unreleased]` to `## [0.2.0] - YYYY-MM-DD`, add a fresh empty
   `## [Unreleased]` above it and update the links at the bottom.
4. Commit and tag:

   ```sh
   git commit -am "chore: release v0.2.0"
   git tag -a v0.2.0 -m "v0.2.0"
   git push origin main v0.2.0
   ```

5. Watch the **Actions** tab; the release appears under **Releases** when the workflow finishes.

A tag with a pre-release suffix (e.g. `v0.2.0-rc.1`, with the same version in `Cargo.toml`) is
published as a GitHub pre-release.

If the workflow fails, fix the problem, delete the tag (`git push --delete origin v0.2.0` and
`git tag -d v0.2.0`) and tag again.
