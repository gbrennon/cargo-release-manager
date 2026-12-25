use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    pub name: String,
    pub version: String,
    pub manifest_path: PathBuf,
    pub publish: bool,
    pub internal_dependencies: Vec<String>,
}
