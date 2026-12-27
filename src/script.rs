//! Compile and run single-file Rust scripts.
use anyhow::{bail, Context, Result};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::paths;

pub const TEMPLATE: &str = r#"//! {name} — a rustkit script.
//!
//! Run with: rustkit run {name} [args...]

use std::env;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    println!("{name}: {:?}", args);
}
"#;

pub fn resolve_script(name: &str) -> Result<PathBuf> {
    let direct = PathBuf::from(name);
    if name.ends_with(".rs") || name.contains('/') || direct.exists() {
        if direct.exists() {
            return Ok(direct);
        }
        bail!("script not found: {}", direct.display());
    }
    let p = paths::scripts_dir().join(format!("{}.rs", name));
    if p.exists() {
        Ok(p)
    } else {
        bail!(
            "script not found: {} (looked in {})",
            name,
            paths::scripts_dir().display()
        )
    }
}

pub fn source_hash(source: &Path) -> Result<String> {
    let bytes = fs::read(source).with_context(|| format!("read {}", source.display()))?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    let digest = hasher.finalize();
    Ok(digest
        .iter()
        .take(8)
        .map(|b| format!("{:02x}", b))
        .collect::<String>())
}

pub fn binary_path(source: &Path) -> Result<PathBuf> {
    let stem = source
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("script");
    let hash = source_hash(source)?;
    Ok(paths::cache_dir().join(format!("{}-{}", stem, hash)))
}

pub fn needs_compile(_source: &Path, bin: &Path) -> bool {
    !bin.exists()
}

fn cleanup_stale(stem: &str, keep: &Path) {
    let prefix = format!("{}-", stem);
    if let Ok(rd) = fs::read_dir(paths::cache_dir()) {
        for e in rd.flatten() {
            let p = e.path();
            if p == keep {
                continue;
            }
            let stale = p
                .file_name()
                .and_then(|s| s.to_str())
                .map(|n| n.starts_with(&prefix))
                .unwrap_or(false);
            if stale {
                let _ = fs::remove_file(&p);
            }
        }
    }
}

pub fn rustc_bin() -> String {
    if let Ok(r) = std::env::var("RUSTC") {
        return r;
    }
    if let Some(home) = std::env::var_os("HOME") {
        let p = std::path::PathBuf::from(home).join(".cargo/bin/rustc");
        if p.exists() {
            return p.display().to_string();
        }
    }
    "rustc".to_string()
}

pub fn cargo_bin() -> String {
    if let Ok(c) = std::env::var("CARGO") {
        return c;
    }
    if let Some(home) = std::env::var_os("HOME") {
        let p = std::path::PathBuf::from(home).join(".cargo/bin/cargo");
        if p.exists() {
            return p.display().to_string();
        }
    }
    "cargo".to_string()
}

pub fn compile(source: &Path, bin: &Path) -> Result<()> {
    fs::create_dir_all(paths::cache_dir())?;
    let rustc = rustc_bin();
    let out = Command::new(&rustc)
        .arg("-O")
        .arg(source)
        .arg("-o")
        .arg(bin)
        .output()
        .with_context(|| format!("run {}", rustc))?;
    if !out.status.success() {
        bail!("rustc failed:\n{}", String::from_utf8_lossy(&out.stderr));
    }
    Ok(())
}

pub fn run_script(name: &str, args: &[String]) -> Result<i32> {
    let src = resolve_script(name)?;
    let bin = binary_path(&src)?;
    let stem = src.file_stem().and_then(|s| s.to_str()).unwrap_or("script");
    cleanup_stale(stem, &bin);
    if needs_compile(&src, &bin) {
        compile(&src, &bin)?;
    }
    let status = Command::new(&bin)
        .args(args)
        .status()
        .with_context(|| format!("run {}", bin.display()))?;
    Ok(status.code().unwrap_or(1))
}

pub fn new_script(name: &str) -> Result<PathBuf> {
    if name.is_empty() || name.contains('/') || name.contains("..") {
        bail!("invalid script name: {}", name);
    }
    let dir = paths::scripts_dir();
    fs::create_dir_all(&dir)?;
    let path = dir.join(format!("{}.rs", name));
    if path.exists() {
        bail!("script already exists: {}", path.display());
    }
    fs::write(&path, TEMPLATE.replace("{name}", name))?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_key_changes_with_content() {
        let dir = std::env::temp_dir().join(format!("rustkit-script-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let src = dir.join("demo.rs");
        fs::write(&src, "fn main() { println!(\"v1\"); }").unwrap();
        let a = binary_path(&src).unwrap();
        fs::write(&src, "fn main() { println!(\"v2\"); }").unwrap();
        let b = binary_path(&src).unwrap();
        assert_ne!(a, b);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn template_is_valid_rust() {
        let src = TEMPLATE.replace("{name}", "demo");
        assert!(src.contains("fn main()"));
        assert!(src.contains("demo: {:?}"));
    }
}
