use std::fs;

use cargo_release_manager_infrastructure::find_manifest;

#[test]
fn finds_the_nearest_parent_cargo_manifest() {
    let directory = tempfile::tempdir().unwrap();
    let nested = directory.path().join("nested/deeper");
    fs::create_dir_all(&nested).unwrap();
    fs::write(
        directory.path().join("Cargo.toml"),
        "[package]\nname = \"fixture\"\nversion = \"1.0.0\"\n",
    )
    .unwrap();

    assert_eq!(
        find_manifest(&nested).unwrap(),
        directory.path().join("Cargo.toml")
    );
}
