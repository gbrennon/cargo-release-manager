use std::fmt;

use crate::Bump;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Version {
    major: u64,
    minor: u64,
    patch: u64,
}

impl Version {
    pub const fn new(major: u64, minor: u64, patch: u64) -> Self {
        Self {
            major,
            minor,
            patch,
        }
    }

    pub const fn major(&self) -> u64 {
        self.major
    }

    pub const fn minor(&self) -> u64 {
        self.minor
    }

    pub const fn patch(&self) -> u64 {
        self.patch
    }
}

pub fn bump_version(version: Version, bump: Bump) -> Version {
    match bump {
        Bump::Major => Version::new(version.major.saturating_add(1), 0, 0),
        Bump::Minor => Version::new(version.major, version.minor.saturating_add(1), 0),
        Bump::Patch => Version::new(
            version.major,
            version.minor,
            version.patch.saturating_add(1),
        ),
    }
}

impl fmt::Display for Version {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn major_bump_increments_major_and_resets_lower_components() {
        assert_eq!(
            bump_version(Version::new(1, 2, 3), Bump::Major),
            Version::new(2, 0, 0)
        );
    }

    #[test]
    fn minor_bump_increments_minor_and_resets_patch() {
        assert_eq!(
            bump_version(Version::new(1, 2, 3), Bump::Minor),
            Version::new(1, 3, 0)
        );
    }

    #[test]
    fn patch_bump_increments_patch() {
        assert_eq!(
            bump_version(Version::new(1, 2, 3), Bump::Patch),
            Version::new(1, 2, 4)
        );
    }

    #[test]
    fn major_bump_saturates_at_u64_max() {
        assert_eq!(
            bump_version(Version::new(u64::MAX, 2, 3), Bump::Major),
            Version::new(u64::MAX, 0, 0)
        );
    }

    #[test]
    fn minor_bump_saturates_at_u64_max() {
        assert_eq!(
            bump_version(Version::new(1, u64::MAX, 3), Bump::Minor),
            Version::new(1, u64::MAX, 0)
        );
    }

    #[test]
    fn patch_bump_saturates_at_u64_max() {
        assert_eq!(
            bump_version(Version::new(1, 2, u64::MAX), Bump::Patch),
            Version::new(1, 2, u64::MAX)
        );
    }

    #[test]
    fn constructor_accessors_and_display_preserve_components() {
        let version = Version::new(1, 2, 3);

        assert_eq!(version.major(), 1);
        assert_eq!(version.minor(), 2);
        assert_eq!(version.patch(), 3);
        assert_eq!(version.to_string(), "1.2.3");
    }
}
