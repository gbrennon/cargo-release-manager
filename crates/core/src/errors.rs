use std::fmt;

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiscoveryError {
    CargoMetadata(String),
    DependencyCycle(String),
    ManifestNotFound(String),
}

impl fmt::Display for DiscoveryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CargoMetadata(error) => write!(formatter, "cargo metadata failed: {error}"),
            Self::DependencyCycle(package) => {
                write!(formatter, "internal dependency cycle includes {package}")
            }
            Self::ManifestNotFound(path) => {
                write!(formatter, "could not find Cargo.toml from {path}")
            }
        }
    }
}

impl std::error::Error for DiscoveryError {}
