use cargo_release_manager_core::{Bump, bump_version, update_manifest_versions};

#[test]
fn bumps_a_semver_version() {
    assert_eq!(bump_version("1.2.3", Bump::Minor).unwrap(), "1.3.0");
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
