# Workspace guide

[Docs index](../README.md) · [Versioning guide](versioning.md) · [Operator manual](../manual.md)

## Discovery

The tool starts at the current directory and searches parent directories for the nearest `Cargo.toml`. It supports single-crate projects and Cargo workspaces.

Workspace packages are discovered through Cargo metadata. Packages marked non-publishable are skipped when calculating publish order.

## Internal dependencies

Path dependencies between workspace packages are treated as internal dependencies. Their manifest version constraints are updated together with the package versions.

## Publish order

`publish` and non-dry-run `release` publish publishable packages after their internal dependencies. Dependency cycles stop the operation with an error.
