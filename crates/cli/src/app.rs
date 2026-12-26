use std::error::Error;
use std::path::{Path, PathBuf};

use cargo_release_manager_core::{Bump, Project, ProjectError};
use cargo_release_manager_infrastructure as infrastructure;
use clap::Parser;

use crate::parser::{BumpLevel, Cli, Command};

pub trait ApplicationPorts {
    fn find_manifest(&self, start: &Path) -> Result<PathBuf, Box<dyn Error>>;
    fn discover_project(&self, manifest: &Path) -> Result<Project, Box<dyn Error>>;
    fn validate_version(&self, version: &str) -> Result<(), Box<dyn Error>>;
    fn bump_version(&self, current: &str, bump: Bump) -> Result<String, Box<dyn Error>>;
    fn update_project_versions(
        &self,
        project: &Project,
        target_version: &str,
    ) -> Result<(), Box<dyn Error>>;
    fn publish(&self, project: &Project, dry_run: bool) -> Result<(), Box<dyn Error>>;
}

#[derive(Debug, Default)]
pub struct InfrastructurePorts;

impl ApplicationPorts for InfrastructurePorts {
    fn find_manifest(&self, start: &Path) -> Result<PathBuf, Box<dyn Error>> {
        Ok(infrastructure::find_manifest(start)?)
    }

    fn discover_project(&self, manifest: &Path) -> Result<Project, Box<dyn Error>> {
        Ok(infrastructure::discover_project(manifest)?)
    }

    fn validate_version(&self, version: &str) -> Result<(), Box<dyn Error>> {
        infrastructure::validate_version(version)
    }

    fn bump_version(&self, current: &str, bump: Bump) -> Result<String, Box<dyn Error>> {
        Ok(infrastructure::bump_version(current, bump)?)
    }

    fn update_project_versions(
        &self,
        project: &Project,
        target_version: &str,
    ) -> Result<(), Box<dyn Error>> {
        Ok(infrastructure::update_project_versions(
            project,
            target_version,
        )?)
    }

    fn publish(&self, project: &Project, dry_run: bool) -> Result<(), Box<dyn Error>> {
        infrastructure::publish(project, dry_run)
    }
}

pub struct Application<P> {
    ports: P,
}

impl<P: ApplicationPorts> Application<P> {
    pub fn new(ports: P) -> Self {
        Self { ports }
    }

    pub fn run(&self, cli: Cli, cwd: &Path) -> Result<(), Box<dyn Error>> {
        let manifest = self.ports.find_manifest(cwd)?;
        let project = self.ports.discover_project(&manifest)?;
        self.execute(cli.command, cli.dry_run, &project, &manifest)
    }

    fn execute(
        &self,
        command: Command,
        dry_run: bool,
        project: &Project,
        manifest: &Path,
    ) -> Result<(), Box<dyn Error>> {
        match command {
            Command::Bump { level, version } => self.handle_bump(project, level, version, dry_run),
            Command::Publish => self.ports.publish(project, dry_run),
            Command::Release { level, version } => {
                self.handle_release(project, manifest, level, version, dry_run)
            }
        }
    }

    fn handle_bump(
        &self,
        project: &Project,
        level: Option<BumpLevel>,
        version: Option<String>,
        dry_run: bool,
    ) -> Result<(), Box<dyn Error>> {
        let target = self.target_version(project, level, version)?;
        if dry_run {
            self.print_bump_plan(project, &target);
        } else {
            self.ports.update_project_versions(project, &target)?;
            println!(
                "updated {} package(s) to {target}",
                project.packages().len()
            );
        }
        Ok(())
    }

    fn handle_release(
        &self,
        project: &Project,
        manifest: &Path,
        level: Option<BumpLevel>,
        version: Option<String>,
        dry_run: bool,
    ) -> Result<(), Box<dyn Error>> {
        let target = self.target_version(project, level, version)?;
        if dry_run {
            self.print_bump_plan(project, &target);
            return self.ports.publish(project, true);
        }
        self.ports.update_project_versions(project, &target)?;
        let released_project = self.ports.discover_project(manifest)?;
        self.ports.publish(&released_project, false)
    }

    fn target_version(
        &self,
        project: &Project,
        level: Option<BumpLevel>,
        version: Option<String>,
    ) -> Result<String, Box<dyn Error>> {
        if let Some(version) = version {
            self.ports.validate_version(&version)?;
            return Ok(version);
        }
        let first = project
            .packages()
            .first()
            .ok_or("Cargo project has no registered packages")?;
        if project
            .packages()
            .iter()
            .any(|package| package.version != first.version)
        {
            let versions = project
                .packages()
                .iter()
                .map(|package| format!("{}={}", package.name, package.version))
                .collect::<Vec<_>>()
                .join(", ");
            return Err(ProjectError::InconsistentVersions(versions).into());
        }
        Ok(self
            .ports
            .bump_version(
                &first.version,
                level.ok_or("missing bump level")?.into(),
            )?)
    }

    fn print_bump_plan(&self, project: &Project, target: &str) {
        println!(
            "would update {} package(s) to {target}",
            project.packages().len()
        );
        for package in project.packages() {
            println!("{}: {} -> {target}", package.name, package.version);
        }
    }
}

pub fn run() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let cwd = std::env::current_dir()?;
    Application::new(InfrastructurePorts).run(cli, &cwd)
}
#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use cargo_release_manager_core::{Package, Project};

    use super::{Application, InfrastructurePorts};

    #[test]
    fn preserves_explicit_version_at_patch_numeric_limit() {
        let version = format!("1.0.{}", u64::MAX);
        let project = Project::new(
            PathBuf::from("Cargo.toml"),
            vec![Package {
                name: "app".to_owned(),
                version: "1.0.0".to_owned(),
                manifest_path: PathBuf::from("Cargo.toml"),
                publish: true,
                internal_dependencies: Vec::new(),
            }],
        );

        assert_eq!(
            Application::new(InfrastructurePorts)
                .target_version(&project, None, Some(version.clone()))
                .unwrap(),
            version
        );
    }
}
