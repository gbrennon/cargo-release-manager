use std::fmt;
use std::fs;

use cargo_release_manager_core::{Bump, Project, Version, bump_version as core_bump_version};
use semver::Version as SemverVersion;
use toml_edit::{DocumentMut, Item, Table, TableLike, Value, value};

const DEPENDENCY_TABLES: [&str; 3] = ["dependencies", "dev-dependencies", "build-dependencies"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VersionError {
    InvalidVersion(String),
    InvalidManifest(String),
    Io(String),
}

impl fmt::Display for VersionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidVersion(version) => write!(formatter, "invalid version: {version}"),
            Self::InvalidManifest(error) => write!(formatter, "invalid Cargo manifest: {error}"),
            Self::Io(error) => write!(formatter, "I/O error: {error}"),
        }
    }
}

impl std::error::Error for VersionError {}

pub fn validate_version(version: &str) -> Result<(), Box<dyn std::error::Error>> {
    SemverVersion::parse(version)
        .map(|_| ())
        .map_err(|error| Box::new(error) as Box<dyn std::error::Error>)
}

pub fn bump_version(current: &str, bump: Bump) -> Result<String, VersionError> {
    let version = SemverVersion::parse(current)
        .map_err(|_| VersionError::InvalidVersion(current.to_owned()))?;
    let version = Version::new(version.major, version.minor, version.patch);
    Ok(core_bump_version(version, bump).to_string())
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
    for (name, item) in document.iter_mut() {
        update_dependency_item(&name, item, target_version, internal_crates);
    }
}

fn update_dependency_item(
    name: &str,
    item: &mut Item,
    target_version: &str,
    internal_crates: &[&str],
) {
    if DEPENDENCY_TABLES.contains(&name) {
        if let Some(table) = item.as_table_mut() {
            update_dependency_table(table, target_version, internal_crates);
        }
        return;
    }
    if let Some(table) = item.as_table_like_mut() {
        for (child_name, child) in table.iter_mut() {
            update_dependency_item(&child_name, child, target_version, internal_crates);
        }
    }
}

pub fn update_project_versions(
    project: &Project,
    target_version: &str,
) -> Result<(), VersionError> {
    update_workspace_manifest(project.manifest_path(), target_version)?;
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

fn update_workspace_manifest(
    manifest_path: &std::path::Path,
    target_version: &str,
) -> Result<(), VersionError> {
    let manifest =
        fs::read_to_string(manifest_path).map_err(|error| VersionError::Io(error.to_string()))?;
    let mut document = parse_manifest(&manifest)?;
    let Some(package) = document
        .get_mut("workspace")
        .and_then(Item::as_table_like_mut)
        .and_then(|workspace| workspace.get_mut("package"))
        .and_then(Item::as_table_like_mut)
    else {
        return Ok(());
    };
    package.insert("version", value(target_version));
    fs::write(manifest_path, document.to_string())
        .map_err(|error| VersionError::Io(error.to_string()))?;
    Ok(())
}

fn update_dependency_table(table: &mut Table, target_version: &str, internal_crates: &[&str]) {
    for (name, dependency) in table.iter_mut() {
        let package_name = dependency_package_name(&name, dependency);
        if !internal_crates
            .iter()
            .any(|crate_name| *crate_name == package_name)
        {
            continue;
        }
        match dependency {
            Item::Value(Value::InlineTable(inline)) => {
                inline.remove("workspace");
                inline.insert("version", Value::from(target_version));
            }
            Item::Value(Value::String(_)) => *dependency = value(target_version),
            _ => {}
        }
    }
}

fn dependency_package_name<'a>(name: &'a str, dependency: &'a Item) -> &'a str {
    dependency
        .as_value()
        .and_then(Value::as_inline_table)
        .and_then(|inline| inline.get("package"))
        .and_then(Value::as_str)
        .unwrap_or(name)
}
