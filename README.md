# bankai

A small Rust CLI for versioning and publishing Cargo projects.

## Quick start

Install from this repository with `cargo install --path .`, then run from a crate or workspace:

```bash
bnk bump patch
bnk --dry-run release --version 1.2.0
bnk publish
```

For a local checkout, use `cargo run --manifest-path /path/to/bankai/Cargo.toml --` before the same arguments.

## Commands

| Command | Purpose |
| --- | --- |
| `bump <major\|minor\|patch>` | Calculate and write the next version. |
| `bump --version X.Y.Z` | Write an explicit version. |
| `release <major\|minor\|patch>` | Bump, rediscover, and publish. |
| `release --version X.Y.Z` | Release an explicit version. |
| `publish` | Publish crates in dependency order. |

Add `--dry-run` to print the planned changes or publish commands without writing or publishing.

## Guides

- [Documentation index](docs/README.md)
- [Versioning guide](docs/guides/versioning.md)
- [Workspace guide](docs/guides/workspaces.md)
- [Operator manual](docs/manual.md)

The tool updates Cargo manifests and internal dependency constraints. It does not manage Git tags, changelogs, forge releases, or non-Cargo artifacts.
