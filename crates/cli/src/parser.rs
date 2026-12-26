use cargo_release_manager_core::Bump;
use clap::{Parser, Subcommand, ValueEnum};

#[derive(Debug, Parser)]
#[command(
    name = "cargo-release-manager",
    version,
    about = "Manage Cargo crate versions and releases"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
    #[arg(long, global = true)]
    pub dry_run: bool,
}

#[derive(Debug, Subcommand)]
pub enum Command {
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
pub enum BumpLevel {
    Major,
    Minor,
    Patch,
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
