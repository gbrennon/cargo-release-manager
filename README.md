# cargo-release-manager

A crate-agnostic Rust CLI for managing versions and crates.io releases for the Cargo project in the current repository.

## Status

Repository scaffold only. Implementation will begin after the remote repository is created and the maintenance loop is explicitly started.

## Planned scope

- Discover the nearest parent `Cargo.toml`.
- Handle single-crate repositories and Cargo workspaces.
- Initially bump all discovered publishable workspace crates to one version.
- Update internal dependency version constraints.
- Publish crates to crates.io in dependency order.

This tool will not manage Git tags, changelogs, forge releases, or non-Cargo artifacts.
