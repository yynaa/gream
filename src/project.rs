use std::path::PathBuf;

use crate::package::{PackageRoot, PackageRootError};

pub fn packages_from_project(
    root: PathBuf,
    libs: &[&str],
) -> Result<Vec<PackageRoot>, PackageRootError> {
    let mut packages = vec![];

    packages.push(PackageRoot::read_from_gleam_call(root.clone())?);

    for lib in libs {
        let mut path = root.clone();
        path.push("build");
        path.push("packages");
        path.push(lib);
        packages.push(PackageRoot::read_from_gleam_call(path)?);
    }

    Ok(packages)
}
