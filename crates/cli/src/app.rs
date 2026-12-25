use std::error::Error;
use std::path::Path;

use cargo_release_manager_core::{Bump, Project};
use cargo_release_manager_infrastructure::{
    bump_version, discover_project, find_manifest, publish, update_project_versions,
    validate_version,
};
use clap::Parser;

use crate::parser::{BumpLevel, Cli, Command};

pub fn run() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let manifest = find_manifest(&std::env::current_dir()?)?;
    let project = discover_project(&manifest)?;
    execute(cli.command, cli.dry_run, &project, &manifest)
}

fn execute(
    command: Command,
    dry_run: bool,
    project: &Project,
    manifest: &Path,
) -> Result<(), Box<dyn Error>> {
    match command {
        Command::Bump { level, version } => handle_bump(project, level, version, dry_run),
        Command::Publish => publish(project, dry_run),
        Command::Release { level, version } => {
            handle_release(project, manifest, level, version, dry_run)
        }
    }
}

fn handle_bump(
    project: &Project,
    level: Option<BumpLevel>,
    version: Option<String>,
    dry_run: bool,
) -> Result<(), Box<dyn Error>> {
    let target = target_version(project, level, version)?;
    if dry_run {
        print_bump_plan(project, &target);
    } else {
        update_project_versions(project, &target)?;
        println!(
            "updated {} package(s) to {target}",
            project.packages().len()
        );
    }
    Ok(())
}

fn handle_release(
    project: &Project,
    manifest: &Path,
    level: Option<BumpLevel>,
    version: Option<String>,
    dry_run: bool,
) -> Result<(), Box<dyn Error>> {
    let target = target_version(project, level, version)?;
    if dry_run {
        print_bump_plan(project, &target);
        return publish(project, true);
    }
    update_project_versions(project, &target)?;
    publish(&discover_project(manifest)?, false)
}

fn target_version(
    project: &Project,
    level: Option<BumpLevel>,
    version: Option<String>,
) -> Result<String, Box<dyn Error>> {
    if let Some(version) = version {
        validate_version(&version)?;
        return Ok(version);
    }
    let current = project
        .packages()
        .first()
        .ok_or("Cargo project has no registered packages")?
        .version
        .as_str();
    Ok(bump_version(
        current,
        level.ok_or("missing bump level")?.into(),
    )?)
}

fn print_bump_plan(project: &Project, target: &str) {
    println!(
        "would update {} package(s) to {target}",
        project.packages().len()
    );
    for package in project.packages() {
        println!("{}: {} -> {target}", package.name, package.version);
    }
}
#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use cargo_release_manager_core::{Package, Project};

    use super::target_version;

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
            target_version(&project, None, Some(version.clone())).unwrap(),
            version
        );
    }
}
