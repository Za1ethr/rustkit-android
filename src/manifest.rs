//! Script manifest and built-in command catalog.
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::fs;

use crate::paths;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScriptEntry {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub path: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Manifest {
    #[serde(default)]
    pub scripts: Vec<ScriptEntry>,
}

pub fn load() -> Manifest {
    let path = paths::manifest_path();
    fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save(m: &Manifest) -> Result<()> {
    let path = paths::manifest_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, serde_json::to_string_pretty(m)?)?;
    Ok(())
}

/// Built-in subcommands, kept in sync with the CLI.
pub const BUILTINS: &[(&str, &str)] = &[
    (
        "doctor",
        "environment diagnostics (rustc/cargo, Android, dirs)",
    ),
    (
        "init",
        "rescan the scripts directory and write manifest.json",
    ),
    ("list", "list built-in commands and scripts"),
    ("run", "compile and run a Rust script by name or path"),
    ("new", "create a new Rust script from the template"),
    ("json", "format / validate / query JSON"),
    ("hash", "SHA-256 of a file or stdin"),
    ("b64", "base64 encode/decode"),
    ("text", "text statistics (lines/words/chars/bytes)"),
    ("fs", "filesystem tree / find / size"),
    ("port", "TCP port check"),
    ("sys", "system information"),
    ("time", "current time in epoch / ISO-8601"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtins_are_unique() {
        let mut names: Vec<&str> = BUILTINS.iter().map(|(n, _)| *n).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), BUILTINS.len());
    }
}
