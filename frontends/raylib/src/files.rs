//! Finds pictures, letters and models. A mod's file is used instead of the game's own.

use std::path::{Path, PathBuf};

#[derive(Clone)]
pub struct Files {
    /// Where to look, first to last.
    dirs: Vec<PathBuf>,
}

impl Files {
    pub fn new(root: &Path, mods: &[String]) -> Files {
        // The last mod wins, like with the numbers.
        let mut dirs: Vec<PathBuf> = mods.iter().rev().map(|m| root.join("mods").join(m)).collect();
        dirs.push(root.join("data"));
        Files { dirs }
    }
    /// `name` is something like "models/whip.obj". Everything is read here and handed to raylib as bytes,
    /// because raylib can't open folders like C:\Users\João on Windows.
    pub fn read(&self, name: &str) -> Result<Vec<u8>, String> {
        self.dirs
            .iter()
            .find_map(|d| std::fs::read(d.join(name)).ok())
            .ok_or(format!("data/{name} is missing"))
    }
}
