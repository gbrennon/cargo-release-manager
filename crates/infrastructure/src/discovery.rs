use std::collections::HashSet;
use std::fmt;
use std::path::{Path, PathBuf};

use cargo_metadata::MetadataCommand;
use cargo_release_manager_core::{Package, Project};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiscoveryError {
    CargoMetadata(String),
    ManifestNotFound(String),
}

impl fmt::Display for DiscoveryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CargoMetadata(error) => write!(formatter, "cargo metadata failed: {error}"),
            Self::ManifestNotFound(path) => {
                write!(formatter, "could not find Cargo.toml from {path}")
            }
        }
    }
}

impl std::error::Error for DiscoveryError {}

pub fn find_manifest(start: &Path) -> Result<PathBuf, DiscoveryError> {
    let mut directory = start.to_path_buf();
    loop {
        let manifest = directory.join("Cargo.toml");
        if manifest.is_file() {
            return Ok(manifest);
        }
        if !directory.pop() {
            return Err(DiscoveryError::ManifestNotFound(
                start.display().to_string(),
            ));
        }
    }
}

pub fn discover_project(manifest_path: &Path) -> Result<Project, DiscoveryError> {
    let metadata = MetadataCommand::new()
        .manifest_path(manifest_path)
        .no_deps()
        .exec()
        .map_err(|error| DiscoveryError::CargoMetadata(error.to_string()))?;
    let workspace_members: HashSet<_> = metadata.workspace_members.iter().collect();
    let packages = metadata
        .packages
        .into_iter()
        .filter(|package| workspace_members.contains(&package.id))
        .map(|package| Package {
            name: package.name.to_string(),
            version: package.version.to_string(),
            manifest_path: package.manifest_path.into_std_path_buf(),
            publish: package
                .publish
                .as_ref()
                .is_none_or(|registries| !registries.is_empty()),
            internal_dependencies: package
                .dependencies
                .into_iter()
                .filter(|dependency| dependency.source.is_none())
                .map(|dependency| dependency.name.to_string())
                .collect(),
        })
        .collect();
    Ok(Project::new(manifest_path.to_path_buf(), packages))
}
