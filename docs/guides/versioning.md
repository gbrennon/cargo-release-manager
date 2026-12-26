# Versioning guide

[Docs index](../README.md) · [Operator manual](../manual.md) · [Project README](../../README.md)

## Choose a bump

```bash
bnk bump major
bnk bump minor
bnk bump patch
```

Major resets minor and patch. Minor resets patch. Patch increments patch.

## Set an explicit version

```bash
bnk bump --version 2.0.0
bnk release --version 2.0.0
```

The value must be valid semantic version syntax. An implicit bump requires every discovered package to have the same current version; mixed-version workspaces fail instead of choosing an arbitrary package.

## Preview first

```bash
bnk --dry-run bump patch
bnk --dry-run release --version 2.0.0
```

A bump preview lists package changes. A release preview lists the publish commands without editing manifests or publishing crates.
