use cargo_release_manager_core::Bump;
use cargo_release_manager_infrastructure::{
    bump_version, update_manifest_versions, validate_version,
};

#[test]
fn bumps_a_semver_version() {
    assert_eq!(bump_version("1.2.3", Bump::Minor).unwrap(), "1.3.0");
}

#[test]
fn bumps_maxed_patch_without_panicking() {
    let version = format!("1.2.{}", u64::MAX);
    assert_eq!(bump_version(&version, Bump::Patch).unwrap(), version);
}
#[test]
fn preserves_original_semver_parse_diagnostic_for_invalid_version() {
    let error = validate_version("not-a-version").unwrap_err();

    assert_eq!(
        error.to_string(),
        "unexpected character 'n' while parsing major version number"
    );
    assert_ne!(error.to_string(), "invalid version: not-a-version");
}

#[test]
fn updates_package_and_internal_dependency_versions() {
    let manifest = r#"
[package]
name = "app"
version = "1.2.3"

[dependencies]
core = { path = "../core", version = "1.2.3" }
external = "4"
"#;

    let updated = update_manifest_versions(manifest, "2.0.0", &["app", "core"]).unwrap();

    assert!(updated.contains("version = \"2.0.0\""));
    assert!(updated.contains("core = { path = \"../core\", version = \"2.0.0\" }"));
    assert!(updated.contains("external = \"4\""));
}

#[test]
fn updates_nested_and_aliased_internal_dependencies() {
    let manifest = r#"
[package]
name = "app"
version = "1.2.3"

[target.'cfg(unix)'.dependencies]
core_alias = { package = "core", path = "../core", version = "1.2.3" }
"#;

    let updated = update_manifest_versions(manifest, "2.0.0", &["app", "core"]).unwrap();

    assert!(updated.contains("version = \"2.0.0\""));
    assert!(
        updated.contains(
            "core_alias = { package = \"core\", path = \"../core\", version = \"2.0.0\" }"
        )
    );
}
