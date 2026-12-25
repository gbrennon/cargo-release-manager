use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use cargo_metadata::MetadataCommand;

use crate::{DiscoveryError, Package};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    manifest_path: PathBuf,
    packages: Vec<Package>,
}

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

impl Project {
    pub fn discover(manifest_path: &Path) -> Result<Self, DiscoveryError> {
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
        Ok(Self {
            manifest_path: manifest_path.to_path_buf(),
            packages,
        })
    }

    pub fn manifest_path(&self) -> &Path {
        &self.manifest_path
    }

    pub fn packages(&self) -> &[Package] {
        &self.packages
    }

    pub fn publish_order(&self) -> Result<Vec<String>, DiscoveryError> {
        let packages: HashMap<_, _> = self
            .packages
            .iter()
            .filter(|package| package.publish)
            .map(|package| (package.name.as_str(), package))
            .collect();
        let mut visited = HashSet::new();
        let mut visiting = HashSet::new();
        let mut order = Vec::new();
        let mut roots = packages.values().collect::<Vec<_>>();
        roots.sort_by(|left, right| left.name.cmp(&right.name));
        for package in roots {
            visit(package, &packages, &mut visited, &mut visiting, &mut order)?;
        }
        Ok(order)
    }
}

fn visit(
    package: &Package,
    packages: &HashMap<&str, &Package>,
    visited: &mut HashSet<String>,
    visiting: &mut HashSet<String>,
    order: &mut Vec<String>,
) -> Result<(), DiscoveryError> {
    if visited.contains(&package.name) {
        return Ok(());
    }
    if !visiting.insert(package.name.clone()) {
        return Err(DiscoveryError::DependencyCycle(package.name.clone()));
    }
    for dependency in &package.internal_dependencies {
        if let Some(dependency_package) = packages.get(dependency.as_str()) {
            visit(dependency_package, packages, visited, visiting, order)?;
        }
    }
    visiting.remove(&package.name);
    visited.insert(package.name.clone());
    order.push(package.name.clone());
    Ok(())
}
