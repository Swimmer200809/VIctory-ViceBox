// ViceBox - Lightweight Launcher & 16GB Low-RAM Optimizer
// Copyright (C) 2026 @Swimmer
// Licensed under the GNU General Public License v3.0 (GPL-3.0)
//
// Embeds app.rc (version info and the author's copyright) into the executable, so it is visible
// in the file's Properties -> Details as well as in the window. The Windows SDK's resource
// compiler is not on PATH by default, so it is located under Windows Kits; if it cannot be
// found the build carries on without the resource rather than failing.

use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=build.rs");

    let Some(rc) = find_rc() else {
        println!("cargo:warning=rc.exe not found; building without version information");
        return;
    };
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
    let res = out.join("vicebox.res");
    let status = Command::new(&rc)
        .arg("/nologo")
        .arg("/fo")
        .arg(&res)
        .arg("app.rc")
        .status();
    match status {
        Ok(s) if s.success() && res.is_file() => {
            println!("cargo:rustc-link-arg={}", res.display());
        }
        _ => println!("cargo:warning=rc.exe failed; building without version information"),
    }
}

fn find_rc() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path) {
            let candidate = dir.join("rc.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    let kits = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let mut versions: Vec<(Vec<u64>, PathBuf)> = std::fs::read_dir(kits)
        .ok()?
        .flatten()
        .filter_map(|entry| {
            let candidate = entry.path().join("x64").join("rc.exe");
            if !candidate.is_file() {
                return None;
            }
            let key = entry
                .file_name()
                .to_string_lossy()
                .split('.')
                .map(|part| part.parse::<u64>().unwrap_or(0))
                .collect();
            Some((key, candidate))
        })
        .collect();
    versions.sort();
    versions.pop().map(|(_, path)| path)
}
