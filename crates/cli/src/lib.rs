use std::error::Error;
use std::process::Command as ProcessCommand;

use cargo_release_manager_core::{
    Bump, Project, bump_version, find_manifest, update_project_versions,
};
use clap::{Parser, Subcommand, ValueEnum};

#[derive(Debug, Parser)]
#[command(
    name = "cargo-release-manager",
    version,
    about = "Manage Cargo crate versions and releases"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
    #[arg(long, global = true)]
    dry_run: bool,
}

#[derive(Debug, Subcommand)]
enum Command {
    Bump {
        #[arg(value_enum, required_unless_present = "version")]
        level: Option<BumpLevel>,
        #[arg(long, conflicts_with = "level")]
        version: Option<String>,
    },
    Publish,
    Release {
        #[arg(value_enum, required_unless_present = "version")]
        level: Option<BumpLevel>,
        #[arg(long, conflicts_with = "level")]
        version: Option<String>,
    },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum BumpLevel {
    Major,
    Minor,
    Patch,
}

pub fn run() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let manifest = find_manifest(&std::env::current_dir()?)?;
    let project = Project::discover(&manifest)?;
    execute(cli.command, cli.dry_run, &project, &manifest)
}

fn execute(
    command: Command,
    dry_run: bool,
    project: &Project,
    manifest: &std::path::Path,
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
    manifest: &std::path::Path,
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
    publish(&Project::discover(manifest)?, false)
}

fn target_version(
    project: &Project,
    level: Option<BumpLevel>,
    version: Option<String>,
) -> Result<String, Box<dyn Error>> {
    if let Some(version) = version {
        semver::Version::parse(&version)?;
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

fn publish(project: &Project, dry_run: bool) -> Result<(), Box<dyn Error>> {
    for package in project.publish_order()? {
        let command = format!("cargo publish -p {package} --locked");
        if dry_run {
            println!("{command}");
            continue;
        }
        let status = ProcessCommand::new("cargo")
            .args(["publish", "-p", package.as_str(), "--locked"])
            .status()?;
        if !status.success() {
            return Err(format!("{command} failed with {status}").into());
        }
    }
    Ok(())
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

impl From<BumpLevel> for Bump {
    fn from(level: BumpLevel) -> Self {
        match level {
            BumpLevel::Major => Self::Major,
            BumpLevel::Minor => Self::Minor,
            BumpLevel::Patch => Self::Patch,
        }
    }
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::{Cli, Command};

    #[test]
    fn parses_a_patch_bump_command() {
        let cli = Cli::try_parse_from(["cargo-release-manager", "bump", "patch"]).unwrap();
        assert!(matches!(cli.command, Command::Bump { .. }));
    }

    #[test]
    fn parses_an_explicit_version() {
        let cli =
            Cli::try_parse_from(["cargo-release-manager", "bump", "--version", "2.0.0"]).unwrap();
        assert!(matches!(cli.command, Command::Bump { .. }));
    }
}
