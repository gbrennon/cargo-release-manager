use std::error::Error;
use std::process::Command as ProcessCommand;

use cargo_release_manager_core::Project;

pub fn publish(project: &Project, dry_run: bool) -> Result<(), Box<dyn Error>> {
    for package in project.publish_order()? {
        let command = format!("cargo publish -p {package} --locked");
        if dry_run {
            println!("{command}");
            continue;
        }
        let status = ProcessCommand::new("cargo")
            .args(["publish", "-p", package.as_str(), "--locked"])
            .status()?;
        if !status.success() {
            return Err(format!("{command} failed with {status}").into());
        }
    }
    Ok(())
}
