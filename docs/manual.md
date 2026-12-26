# Operator manual

[Docs index](README.md) · [Versioning guide](guides/versioning.md) · [Workspace guide](guides/workspaces.md) · [Project README](../README.md)

## 1. Preview

Run a dry run from the repository or workspace root:

```bash
bnk --dry-run bump patch
bnk --dry-run release patch
```

Check the target version and publish order before changing files.

## 2. Update versions

Run an explicit bump or version:

```bash
bnk bump minor
bnk bump --version 1.4.0
```

All discovered package manifests and internal dependency constraints are updated together. Mixed current versions must be resolved before an implicit bump.

## 3. Publish

Publish an already-versioned project with:

```bash
bnk publish
```

The command uses `cargo publish --locked` in dependency order.

## 4. Release

Use `release` when versioning and publishing belong to one operation:

```bash
bnk release patch
bnk release --version 1.4.0
```

The project is rediscovered after version updates before publishing.

## Safety checklist

- Preview with `--dry-run`.
- Resolve mixed package versions before an implicit bump.
- Confirm internal path dependencies are ready.
- Run from the intended repository or workspace.

For layout details, see the [workspace guide](guides/workspaces.md).
