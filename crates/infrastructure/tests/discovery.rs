use std::fs;
use std::path::Path;

use cargo_release_manager_infrastructure::discover_project;
use tempfile::TempDir;

#[test]
fn discovers_all_packages_registered_by_a_workspace_manifest() {
    let fixture = workspace_fixture();

    let project = discover_project(&fixture.path().join("Cargo.toml")).unwrap();
    let mut names = project
        .packages()
        .iter()
        .map(|package| package.name.as_str())
        .collect::<Vec<_>>();
    names.sort_unstable();

    assert_eq!(names, vec!["app", "core", "fixture-root"]);
}

#[test]
fn orders_workspace_packages_by_internal_dependencies() {
    let fixture = workspace_fixture();

    let project = discover_project(&fixture.path().join("Cargo.toml")).unwrap();

    assert_eq!(
        project.publish_order().unwrap(),
        ["core", "app", "fixture-root"]
    );
}

fn workspace_fixture() -> TempDir {
    let directory = tempfile::tempdir().unwrap();
    write(
        directory.path().join("Cargo.toml"),
        r#"[package]
name = "fixture-root"
version = "1.0.0"
edition = "2024"

[dependencies]
app = { path = "crates/app", version = "1.0.0" }

[workspace]
members = ["crates/core", "crates/app"]
resolver = "3"
"#,
    );
    write(directory.path().join("src/lib.rs"), "");
    write(directory.path().join("crates/core/src/lib.rs"), "");
    write(directory.path().join("crates/app/src/lib.rs"), "");
    write(
        directory.path().join("crates/core/Cargo.toml"),
        r#"[package]
name = "core"
version = "1.0.0"
edition = "2024"
"#,
    );
    write(
        directory.path().join("crates/app/Cargo.toml"),
        r#"[package]
name = "app"
version = "1.0.0"
edition = "2024"

[dependencies]
core = { path = "../core", version = "1.0.0" }
"#,
    );
    directory
}

fn write(path: impl AsRef<Path>, contents: &str) {
    let path = path.as_ref();
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
}
