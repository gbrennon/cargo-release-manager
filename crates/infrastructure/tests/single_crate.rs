use std::fs;

use cargo_release_manager_infrastructure::discover_project;

#[test]
fn treats_a_root_package_without_workspace_members_as_a_single_crate() {
    let directory = tempfile::tempdir().unwrap();
    fs::write(
        directory.path().join("Cargo.toml"),
        "[package]\nname = \"single\"\nversion = \"1.0.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    fs::create_dir(directory.path().join("src")).unwrap();
    fs::write(directory.path().join("src/lib.rs"), "").unwrap();

    let project = discover_project(&directory.path().join("Cargo.toml")).unwrap();

    assert_eq!(project.packages().len(), 1);
    assert_eq!(project.publish_order().unwrap(), ["single"]);
}
