<<<<<<< HEAD
use crate::deps::Dependencies;
use crate::log_info_ln;
=======
use crate::{deps::Dependencies, log_info_ln};
>>>>>>> 29fc0baa69ab9d78ccc4ff8c2c36248aa2bc0d91
use serde::Serialize;
use std::{collections::HashMap, path::PathBuf};

#[derive(Debug, Serialize)]
pub struct VcpkgDependency {
    pub name: String,
    pub features: Vec<String>,
}

pub fn pull_packages(packages: Vec<VcpkgDependency>, triplet: &str, deps: &mut Dependencies, debug: bool) {
    if packages.is_empty() {
        return;
    }

    deps.incdirs.push(format!("bin/vcpkg_installed/{}/include", triplet).into());
    if debug {
        deps.libdirs.push(format!("bin/vcpkg_installed/{}/debug/lib", triplet).into());
        deps.rpaths.push(format!("bin/vcpkg_installed/{}/debug/lib", triplet).into());
    } else {
        deps.libdirs.push(format!("bin/vcpkg_installed/{}/lib", triplet).into());
        deps.rpaths.push(format!("bin/vcpkg_installed/{}/lib", triplet).into());
    }

    let _ = std::fs::create_dir("bin");
    let mut data = HashMap::new();
    data.insert("dependencies".to_string(), packages);
    let manifest = serde_json::to_string_pretty(&data).unwrap();
    if let Ok(old_manifest) = std::fs::read_to_string("bin/vcpkg.json")
        && manifest == old_manifest
    {
        return;
    }
    std::fs::write("bin/vcpkg.json", manifest).unwrap();

    log_info_ln!("{:-<80}", "pulling vcpkg dependencies");
    let _ = std::process::Command::new("vcpkg")
        .current_dir("bin")
        .arg("install")
        .arg("--triplet")
        .arg(triplet)
        .output();
}

pub fn run_pkgconfig(packages: Vec<&PathBuf>, debug: bool) -> Vec<String> {
    if packages.is_empty() {
        return vec![];
    }

    let pkg_config_path = PathBuf::from("bin/vcpkg_installed/x64-linux/")
        .join(if debug { "debug/lib/pkgconfig" } else { "lib/pkgconfig" })
        .canonicalize()
        .unwrap();

    let output = std::process::Command::new("pkgconf")
        .env("PKG_CONFIG_PATH", pkg_config_path)
        .arg("--libs-only-l")
        .args(packages)
        .output()
        .unwrap();

    String::from_utf8_lossy(&output.stdout)
        .split_whitespace()
        .map(|l| l.strip_prefix("-l").unwrap_or(l).to_owned())
        .collect()
}
