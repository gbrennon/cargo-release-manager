use std::fs;

use semver::Version;
use toml_edit::{DocumentMut, Item, Table, TableLike, Value, value};

use crate::{Bump, Project, VersionError};

pub fn bump_version(current: &str, bump: Bump) -> Result<String, VersionError> {
    let mut version =
        Version::parse(current).map_err(|_| VersionError::InvalidVersion(current.to_owned()))?;
    version.pre = semver::Prerelease::EMPTY;
    version.build = semver::BuildMetadata::EMPTY;
    match bump {
        Bump::Major => {
            version.major += 1;
            version.minor = 0;
            version.patch = 0;
        }
        Bump::Minor => {
            version.minor += 1;
            version.patch = 0;
        }
        Bump::Patch => version.patch += 1,
    }
    Ok(version.to_string())
}

pub fn update_manifest_versions(
    manifest: &str,
    target_version: &str,
    internal_crates: &[&str],
) -> Result<String, VersionError> {
    let mut document = parse_manifest(manifest)?;
    update_package_version(&mut document, target_version)?;
    update_manifest_dependencies(&mut document, target_version, internal_crates);
    Ok(document.to_string())
}

fn parse_manifest(manifest: &str) -> Result<DocumentMut, VersionError> {
    manifest
        .parse::<DocumentMut>()
        .map_err(|error| VersionError::InvalidManifest(error.to_string()))
}

fn update_package_version(
    document: &mut DocumentMut,
    target_version: &str,
) -> Result<(), VersionError> {
    let inherited = document
        .get("package")
        .and_then(Item::as_table_like)
        .and_then(|package| package.get("version"))
        .and_then(Item::as_table_like)
        .is_some_and(package_version_is_inherited);
    if inherited {
        return update_workspace_package_version(document, target_version);
    }
    let package = document
        .get_mut("package")
        .and_then(Item::as_table_like_mut)
        .ok_or_else(|| VersionError::InvalidManifest("missing [package] table".to_owned()))?;
    package.insert("version", value(target_version));
    Ok(())
}

fn package_version_is_inherited(version: &dyn TableLike) -> bool {
    version
        .get("workspace")
        .and_then(Item::as_value)
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

fn update_workspace_package_version(
    document: &mut DocumentMut,
    target_version: &str,
) -> Result<(), VersionError> {
    if let Some(package) = document
        .get_mut("workspace")
        .and_then(Item::as_table_like_mut)
        .and_then(|workspace| workspace.get_mut("package"))
        .and_then(Item::as_table_like_mut)
    {
        package.insert("version", value(target_version));
    }
    Ok(())
}

fn update_manifest_dependencies(
    document: &mut DocumentMut,
    target_version: &str,
    internal_crates: &[&str],
) {
    for dependency_table_name in ["dependencies", "dev-dependencies", "build-dependencies"] {
        update_named_dependency_table(
            document,
            dependency_table_name,
            target_version,
            internal_crates,
        );
    }
    if let Some(workspace) = document
        .get_mut("workspace")
        .and_then(Item::as_table_like_mut)
        .and_then(|workspace| workspace.get_mut("dependencies"))
        .and_then(Item::as_table_mut)
    {
        update_dependency_table(workspace, target_version, internal_crates);
    }
}

fn update_named_dependency_table(
    document: &mut DocumentMut,
    name: &str,
    target_version: &str,
    internal_crates: &[&str],
) {
    if let Some(table) = document.get_mut(name).and_then(Item::as_table_mut) {
        update_dependency_table(table, target_version, internal_crates);
    }
}

pub fn update_project_versions(
    project: &Project,
    target_version: &str,
) -> Result<(), VersionError> {
    let internal_crates = project
        .packages()
        .iter()
        .map(|package| package.name.as_str())
        .collect::<Vec<_>>();
    for package in project.packages() {
        let manifest = fs::read_to_string(&package.manifest_path)
            .map_err(|error| VersionError::Io(error.to_string()))?;
        let updated = update_manifest_versions(&manifest, target_version, &internal_crates)?;
        fs::write(&package.manifest_path, updated)
            .map_err(|error| VersionError::Io(error.to_string()))?;
    }
    Ok(())
}

fn update_dependency_table(table: &mut Table, target_version: &str, internal_crates: &[&str]) {
    for (name, dependency) in table.iter_mut() {
        if !internal_crates.iter().any(|crate_name| name == *crate_name) {
            continue;
        }
        match dependency {
            Item::Value(Value::InlineTable(inline)) if inline.get("path").is_some() => {
                inline.insert("version", Value::from(target_version));
            }
            Item::Value(Value::String(_)) => *dependency = value(target_version),
            _ => {}
        }
    }
}
