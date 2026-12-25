use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectError {
    DependencyCycle(String),
}

impl fmt::Display for ProjectError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DependencyCycle(package) => {
                write!(formatter, "internal dependency cycle includes {package}")
            }
        }
    }
}

impl std::error::Error for ProjectError {}
