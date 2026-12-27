//! Where rustkit keeps its scripts, cache and manifest.
use std::env;
use std::path::PathBuf;

pub fn home() -> PathBuf {
    if let Some(h) = env::var_os("RUSTKIT_HOME") {
        return PathBuf::from(h);
    }
    let base = env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join(".rustkit")
}

pub fn scripts_dir() -> PathBuf {
    home().join("scripts")
}

pub fn cache_dir() -> PathBuf {
    home().join("cache")
}

pub fn manifest_path() -> PathBuf {
    home().join("manifest.json")
}
