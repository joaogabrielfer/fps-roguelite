//! Writes down which rules this is, so a recording knows with which ones it plays back the same.
use std::{fs, path::Path, process::Command};

fn walk(dir: &Path, all: &mut Vec<std::path::PathBuf>) {
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() { walk(&p, all) } else { all.push(p) }
    }
}

fn main() {
    println!("cargo:rerun-if-changed=src");
    let mut all = vec![];
    walk(Path::new("src"), &mut all);
    all.sort();
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for p in all {
        // Windows may have other ends of lines.
        for b in fs::read(p).unwrap_or_default().into_iter().filter(|b| *b != b'\r') {
            h = (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    println!("cargo:rustc-env=SIM_RULES={h:016x}");
    let commit = Command::new("git").args(["rev-parse", "--short=10", "HEAD"]).output().ok().filter(|o| o.status.success());
    println!("cargo:rustc-env=SIM_COMMIT={}", commit.map_or(String::new(), |o| String::from_utf8_lossy(&o.stdout).trim().to_string()));
}
