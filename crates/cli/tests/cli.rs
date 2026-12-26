use cargo_release_manager_cli::{Cli, Command};
use clap::Parser;

#[test]
fn parses_a_patch_bump_command() {
    let cli = Cli::try_parse_from(["cargo-release-manager", "bump", "patch"]).unwrap();
    assert!(matches!(cli.command, Command::Bump { .. }));
}

#[test]
fn parses_an_explicit_version() {
    let cli = Cli::try_parse_from(["cargo-release-manager", "bump", "--version", "2.0.0"]).unwrap();
    assert!(matches!(cli.command, Command::Bump { .. }));
}
