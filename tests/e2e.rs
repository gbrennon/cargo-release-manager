use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use cargo_release_manager_cli::{Application, ApplicationPorts, Cli};
use cargo_release_manager_core::{Bump, Package, Project};
use clap::Parser;

fn project(version: &str) -> Project {
    Project::new(
        PathBuf::from("Cargo.toml"),
        vec![Package {
            name: "app".to_owned(),
            version: version.to_owned(),
            manifest_path: PathBuf::from("Cargo.toml"),
            publish: true,
            internal_dependencies: Vec::new(),
        }],
    )
}

fn mixed_version_project() -> Project {
    Project::new(
        PathBuf::from("Cargo.toml"),
        vec![
            Package {
                name: "app".to_owned(),
                version: "1.0.0".to_owned(),
                manifest_path: PathBuf::from("app/Cargo.toml"),
                publish: true,
                internal_dependencies: Vec::new(),
            },
            Package {
                name: "core".to_owned(),
                version: "1.1.0".to_owned(),
                manifest_path: PathBuf::from("core/Cargo.toml"),
                publish: true,
                internal_dependencies: Vec::new(),
            },
        ],
    )
}

struct BumpDryRunFake {
    project: Project,
    bumped: Rc<RefCell<Vec<(String, Bump)>>>,
    updates: Rc<RefCell<Vec<String>>>,
    publishes: Rc<RefCell<Vec<bool>>>,
}

impl ApplicationPorts for BumpDryRunFake {
    fn find_manifest(&self, _start: &Path) -> Result<PathBuf, Box<dyn std::error::Error>> {
        Ok(PathBuf::from("Cargo.toml"))
    }

    fn discover_project(&self, _manifest: &Path) -> Result<Project, Box<dyn std::error::Error>> {
        Ok(self.project.clone())
    }

    fn validate_version(&self, _version: &str) -> Result<(), Box<dyn std::error::Error>> {
        Ok(())
    }

    fn bump_version(
        &self,
        current: &str,
        bump: Bump,
    ) -> Result<String, Box<dyn std::error::Error>> {
        self.bumped.borrow_mut().push((current.to_owned(), bump));
        Ok("1.1.0".to_owned())
    }

    fn update_project_versions(
        &self,
        _project: &Project,
        target: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.updates.borrow_mut().push(target.to_owned());
        Ok(())
    }

    fn publish(&self, _project: &Project, dry_run: bool) -> Result<(), Box<dyn std::error::Error>> {
        self.publishes.borrow_mut().push(dry_run);
        Ok(())
    }
}

struct ReleaseFake {
    projects: RefCell<Vec<Project>>,
    updates: Rc<RefCell<Vec<String>>>,
    publishes: Rc<RefCell<Vec<(String, bool)>>>,
}

impl ApplicationPorts for ReleaseFake {
    fn find_manifest(&self, _start: &Path) -> Result<PathBuf, Box<dyn std::error::Error>> {
        Ok(PathBuf::from("Cargo.toml"))
    }

    fn discover_project(&self, _manifest: &Path) -> Result<Project, Box<dyn std::error::Error>> {
        Ok(self.projects.borrow_mut().remove(0))
    }

    fn validate_version(&self, _version: &str) -> Result<(), Box<dyn std::error::Error>> {
        Ok(())
    }

    fn bump_version(
        &self,
        _current: &str,
        _bump: Bump,
    ) -> Result<String, Box<dyn std::error::Error>> {
        Err("release scenario should use the explicit version".into())
    }

    fn update_project_versions(
        &self,
        _project: &Project,
        target: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.updates.borrow_mut().push(target.to_owned());
        Ok(())
    }

    fn publish(&self, project: &Project, dry_run: bool) -> Result<(), Box<dyn std::error::Error>> {
        self.publishes
            .borrow_mut()
            .push((project.packages()[0].version.clone(), dry_run));
        Ok(())
    }
}

struct PublishDryRunFake {
    project: Project,
    publishes: Rc<RefCell<Vec<(String, bool)>>>,
}

impl ApplicationPorts for PublishDryRunFake {
    fn find_manifest(&self, _start: &Path) -> Result<PathBuf, Box<dyn std::error::Error>> {
        Ok(PathBuf::from("Cargo.toml"))
    }

    fn discover_project(&self, _manifest: &Path) -> Result<Project, Box<dyn std::error::Error>> {
        Ok(self.project.clone())
    }

    fn validate_version(&self, _version: &str) -> Result<(), Box<dyn std::error::Error>> {
        Ok(())
    }

    fn bump_version(
        &self,
        _current: &str,
        _bump: Bump,
    ) -> Result<String, Box<dyn std::error::Error>> {
        Err("publish scenario should not bump a version".into())
    }

    fn update_project_versions(
        &self,
        _project: &Project,
        _target: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        Err("publish scenario should not update versions".into())
    }

    fn publish(&self, project: &Project, dry_run: bool) -> Result<(), Box<dyn std::error::Error>> {
        self.publishes
            .borrow_mut()
            .push((project.packages()[0].name.clone(), dry_run));
        Ok(())
    }
}
struct MixedVersionFake {
    project: Project,
    bumped: Rc<RefCell<Vec<(String, Bump)>>>,
    updates: Rc<RefCell<Vec<String>>>,
    publishes: Rc<RefCell<Vec<bool>>>,
}

impl ApplicationPorts for MixedVersionFake {
    fn find_manifest(&self, _start: &Path) -> Result<PathBuf, Box<dyn std::error::Error>> {
        Ok(PathBuf::from("Cargo.toml"))
    }

    fn discover_project(&self, _manifest: &Path) -> Result<Project, Box<dyn std::error::Error>> {
        Ok(self.project.clone())
    }

    fn validate_version(&self, _version: &str) -> Result<(), Box<dyn std::error::Error>> {
        Ok(())
    }

    fn bump_version(
        &self,
        current: &str,
        bump: Bump,
    ) -> Result<String, Box<dyn std::error::Error>> {
        self.bumped.borrow_mut().push((current.to_owned(), bump));
        Ok("2.0.0".to_owned())
    }

    fn update_project_versions(
        &self,
        _project: &Project,
        target: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.updates.borrow_mut().push(target.to_owned());
        Ok(())
    }

    fn publish(&self, _project: &Project, dry_run: bool) -> Result<(), Box<dyn std::error::Error>> {
        self.publishes.borrow_mut().push(dry_run);
        Ok(())
    }
}


#[test]
fn bump_dry_run_parses_and_routes_a_patch_plan_without_writing() {
    let bumped = Rc::new(RefCell::new(Vec::new()));
    let updates = Rc::new(RefCell::new(Vec::new()));
    let publishes = Rc::new(RefCell::new(Vec::new()));
    let fake = BumpDryRunFake {
        project: project("1.0.0"),
        bumped: Rc::clone(&bumped),
        updates: Rc::clone(&updates),
        publishes: Rc::clone(&publishes),
    };
    let cli = Cli::try_parse_from(["cargo-release-manager", "--dry-run", "bump", "minor"]).unwrap();

    Application::new(fake)
        .run(cli, Path::new("fixture"))
        .unwrap();

    assert_eq!(*bumped.borrow(), vec![("1.0.0".to_owned(), Bump::Minor)]);
    assert!(updates.borrow().is_empty());
    assert!(publishes.borrow().is_empty());
}

#[test]
fn release_updates_then_re_discovers_and_publishes_the_new_project() {
    let updates = Rc::new(RefCell::new(Vec::new()));
    let publishes = Rc::new(RefCell::new(Vec::new()));
    let fake = ReleaseFake {
        projects: RefCell::new(vec![project("1.0.0"), project("2.0.0")]),
        updates: Rc::clone(&updates),
        publishes: Rc::clone(&publishes),
    };
    let cli =
        Cli::try_parse_from(["cargo-release-manager", "release", "--version", "2.0.0"]).unwrap();

    Application::new(fake)
        .run(cli, Path::new("fixture"))
        .unwrap();

    assert_eq!(*updates.borrow(), vec!["2.0.0".to_owned()]);
    assert_eq!(*publishes.borrow(), vec![("2.0.0".to_owned(), false)]);
}

#[test]
fn publish_dry_run_routes_the_discovered_project_without_mutation() {
    let publishes = Rc::new(RefCell::new(Vec::new()));
    let fake = PublishDryRunFake {
        project: project("1.0.0"),
        publishes: Rc::clone(&publishes),
    };
    let cli = Cli::try_parse_from(["cargo-release-manager", "--dry-run", "publish"]).unwrap();

    Application::new(fake)
        .run(cli, Path::new("fixture"))
        .unwrap();

    assert_eq!(*publishes.borrow(), vec![("app".to_owned(), true)]);
}

#[test]
fn implicit_bump_rejects_mixed_versions_without_side_effects() {
    let bumped = Rc::new(RefCell::new(Vec::new()));
    let updates = Rc::new(RefCell::new(Vec::new()));
    let publishes = Rc::new(RefCell::new(Vec::new()));
    let fake = MixedVersionFake {
        project: mixed_version_project(),
        bumped: Rc::clone(&bumped),
        updates: Rc::clone(&updates),
        publishes: Rc::clone(&publishes),
    };
    let cli = Cli::try_parse_from(["cargo-release-manager", "bump", "minor"]).unwrap();

    let error = Application::new(fake)
        .run(cli, Path::new("fixture"))
        .unwrap_err();

    assert!(error.to_string().contains("inconsistent package versions"));
    assert!(bumped.borrow().is_empty());
    assert!(updates.borrow().is_empty());
    assert!(publishes.borrow().is_empty());
}
