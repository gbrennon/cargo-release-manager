use std::fs;

use cargo_release_manager_core::Project;
use cargo_release_manager_infrastructure::{discover_project, update_project_versions};
use tempfile::TempDir;

#[test]
fn updates_every_registered_package_manifest_to_one_version() {
    let fixture = workspace_fixture();
    let root_manifest = fixture.path().join("Cargo.toml");
    let project = discover_project(&root_manifest).unwrap();

    update_project_versions(&project, "2.0.0").unwrap();

    for manifest in [
        root_manifest,
        fixture.path().join("crates/core/Cargo.toml"),
        fixture.path().join("crates/app/Cargo.toml"),
    ] {
        let contents = fs::read_to_string(manifest).unwrap();
        assert!(contents.contains("version = \"2.0.0\""));
    }
}

fn workspace_fixture() -> TempDir {
    let directory = tempfile::tempdir().unwrap();
    write(
        directory.path().join("Cargo.toml"),
        r#"[package]
name = "fixture-root"
version = "1.0.0"
edition = "2024"

[workspace]
members = ["crates/core", "crates/app"]
resolver = "3"
"#,
    );
    write(directory.path().join("src/lib.rs"), "");
    write(
        directory.path().join("crates/core/Cargo.toml"),
        r#"[package]
name = "core"
version = "1.0.0"
edition = "2024"
"#,
    );
    write(directory.path().join("crates/core/src/lib.rs"), "");
    write(
        directory.path().join("crates/app/Cargo.toml"),
        r#"[package]
name = "app"
version = "1.0.0"
edition = "2024"
"#,
    );
    write(directory.path().join("crates/app/src/lib.rs"), "");
    directory
}

fn write(path: impl AsRef<std::path::Path>, contents: &str) {
    let path = path.as_ref();
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
}
