use std::fs;

use cargo_release_manager_core::Project;
use cargo_release_manager_infrastructure::{discover_project, update_project_versions};
use tempfile::TempDir;

#[test]
fn updates_a_workspace_inherited_version_at_the_workspace_root() {
    let fixture = inherited_workspace_fixture();
    let root_manifest = fixture.path().join("Cargo.toml");
    let project = discover_project(&root_manifest).unwrap();

    update_project_versions(&project, "2.0.0").unwrap();

    let root = fs::read_to_string(root_manifest).unwrap();
    let member = fs::read_to_string(fixture.path().join("crates/member/Cargo.toml")).unwrap();
    assert!(root.contains("version = \"2.0.0\""));
    assert!(member.contains("version.workspace = true"));
}

fn inherited_workspace_fixture() -> TempDir {
    let directory = tempfile::tempdir().unwrap();
    write(
        directory.path().join("Cargo.toml"),
        r#"[workspace]
members = ["crates/member"]
resolver = "3"

[workspace.package]
version = "1.0.0"

[package]
name = "fixture-root"
version.workspace = true
edition = "2024"
"#,
    );
    write(directory.path().join("src/lib.rs"), "");
    write(
        directory.path().join("crates/member/Cargo.toml"),
        r#"[package]
name = "member"
version.workspace = true
edition = "2024"
"#,
    );
    write(directory.path().join("crates/member/src/lib.rs"), "");
    directory
}

fn write(path: impl AsRef<std::path::Path>, contents: &str) {
    let path = path.as_ref();
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
}
