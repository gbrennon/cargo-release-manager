use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use crate::{Package, ProjectError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    manifest_path: PathBuf,
    packages: Vec<Package>,
}

impl Project {
    pub fn new(manifest_path: PathBuf, packages: Vec<Package>) -> Self {
        Self {
            manifest_path,
            packages,
        }
    }

    pub fn manifest_path(&self) -> &Path {
        &self.manifest_path
    }

    pub fn packages(&self) -> &[Package] {
        &self.packages
    }

    pub fn publish_order(&self) -> Result<Vec<String>, ProjectError> {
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
) -> Result<(), ProjectError> {
    if visited.contains(&package.name) {
        return Ok(());
    }
    if !visiting.insert(package.name.clone()) {
        return Err(ProjectError::DependencyCycle(package.name.clone()));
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn package(name: &str, dependencies: &[&str]) -> Package {
        Package {
            name: name.to_owned(),
            version: "0.1.0".to_owned(),
            manifest_path: PathBuf::from(format!("{name}/Cargo.toml")),
            publish: true,
            internal_dependencies: dependencies.iter().map(|name| (*name).to_owned()).collect(),
        }
    }

    #[test]
    fn publish_order_uses_alphabetical_roots_and_dependencies_first() {
        let project = Project::new(
            PathBuf::from("Cargo.toml"),
            vec![
                package("zeta", &[]),
                package("alpha", &["zeta"]),
                package("beta", &[]),
            ],
        );

        assert_eq!(
            project.publish_order().expect("publish order"),
            vec!["zeta", "alpha", "beta"]
        );
    }

    #[test]
    fn publish_order_rejects_dependency_cycles() {
        let project = Project::new(
            PathBuf::from("Cargo.toml"),
            vec![package("alpha", &["beta"]), package("beta", &["alpha"])],
        );

        assert_eq!(
            project.publish_order(),
            Err(ProjectError::DependencyCycle("alpha".to_owned()))
        );
    }
}
