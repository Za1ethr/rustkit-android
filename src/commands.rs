//! Built-in rustkit commands.
use anyhow::{anyhow, Context, Result};
use base64::Engine;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Write;
use std::net::{TcpStream, ToSocketAddrs};
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::manifest::{self, ScriptEntry};
use crate::paths;
use crate::util::{json_get, print_json, read_bytes, read_text};

fn cmd_output(prog: &str, args: &[&str]) -> Option<String> {
    Command::new(prog)
        .args(args)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
}

fn is_android() -> bool {
    Path::new("/system/build.prop").exists()
        || std::env::var("ANDROID_ROOT").is_ok()
        || fs::read_to_string("/proc/version")
            .map(|s| s.to_lowercase().contains("android"))
            .unwrap_or(false)
}

pub fn doctor() -> Result<i32> {
    let v = json!({
        "rustkit_version": env!("CARGO_PKG_VERSION"),
        "os": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
        "android": is_android(),
        "rustc": cmd_output(&crate::script::rustc_bin(), &["--version"]),
        "cargo": cmd_output(&crate::script::cargo_bin(), &["--version"]),
        "home": paths::home().display().to_string(),
        "scripts_dir": paths::scripts_dir().display().to_string(),
        "manifest": paths::manifest_path().display().to_string(),
        "cache_dir": paths::cache_dir().display().to_string(),
    });
    print_json(&v)?;
    Ok(0)
}

pub fn list(json_out: bool) -> Result<i32> {
    let m = manifest::load();
    let commands: Vec<serde_json::Value> = manifest::BUILTINS
        .iter()
        .map(|(name, desc)| json!({"name": name, "description": desc, "kind": "builtin"}))
        .collect();
    let scripts: Vec<serde_json::Value> = m
        .scripts
        .iter()
        .map(|s| {
            let path = if s.path.is_empty() {
                paths::scripts_dir()
                    .join(format!("{}.rs", s.name))
                    .display()
                    .to_string()
            } else {
                s.path.clone()
            };
            json!({"name": s.name, "description": s.description, "kind": "script", "path": path})
        })
        .collect();

    if json_out {
        print_json(&json!({"commands": commands, "scripts": scripts}))?;
    } else {
        println!("Built-in commands:");
        for (name, desc) in manifest::BUILTINS {
            println!("  {:<8} {}", name, desc);
        }
        println!("\nScripts ({}):", m.scripts.len());
        for s in &m.scripts {
            println!("  {:<16} {}", s.name, s.description);
        }
    }
    Ok(0)
}

pub fn init_scripts() -> Result<i32> {
    let dir = paths::scripts_dir();
    fs::create_dir_all(&dir)?;
    let mut entries = Vec::new();
    for e in fs::read_dir(&dir).with_context(|| format!("read dir {}", dir.display()))? {
        let e = e?;
        let p = e.path();
        if p.extension().and_then(|x| x.to_str()) != Some("rs") {
            continue;
        }
        let name = p
            .file_stem()
            .and_then(|x| x.to_str())
            .unwrap_or("script")
            .to_string();
        let desc = fs::read_to_string(&p)
            .ok()
            .and_then(|s| {
                s.lines()
                    .find(|l| l.trim_start().starts_with("//!"))
                    .map(|l| l.trim_start().trim_start_matches("//!").trim().to_string())
            })
            .unwrap_or_default();
        entries.push(ScriptEntry {
            name,
            description: desc,
            path: p.display().to_string(),
        });
    }
    entries.sort_by(|a, b| a.name.cmp(&b.name));
    let m = manifest::Manifest { scripts: entries };
    manifest::save(&m)?;
    print_json(&m)?;
    Ok(0)
}

pub fn new_script(name: &str) -> Result<i32> {
    let path = crate::script::new_script(name)?;
    let mut m = manifest::load();
    if !m.scripts.iter().any(|s| s.name == name) {
        m.scripts.push(ScriptEntry {
            name: name.to_string(),
            description: "custom script".into(),
            path: path.display().to_string(),
        });
        manifest::save(&m)?;
    }
    println!("{}", path.display());
    Ok(0)
}

pub fn json_format(file: Option<&Path>) -> Result<i32> {
    let text = read_text(file)?;
    let value: serde_json::Value = serde_json::from_str(&text).context("invalid JSON")?;
    println!("{}", serde_json::to_string_pretty(&value)?);
    Ok(0)
}

pub fn json_validate(file: Option<&Path>) -> Result<i32> {
    let text = read_text(file)?;
    match serde_json::from_str::<serde_json::Value>(&text) {
        Ok(_) => {
            print_json(&json!({"valid": true}))?;
            Ok(0)
        }
        Err(e) => {
            print_json(&json!({"valid": false, "error": e.to_string()}))?;
            Ok(1)
        }
    }
}

pub fn json_get_cmd(path: &str, file: Option<&Path>) -> Result<i32> {
    let text = read_text(file)?;
    let value: serde_json::Value = serde_json::from_str(&text).context("invalid JSON")?;
    match json_get(&value, path) {
        Some(v) => {
            println!("{}", serde_json::to_string_pretty(v)?);
            Ok(0)
        }
        None => {
            eprintln!("path not found: {}", path);
            Ok(1)
        }
    }
}

pub fn hash(file: Option<&Path>, json_out: bool) -> Result<i32> {
    let bytes = read_bytes(file)?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    let digest = hasher.finalize();
    let hex = digest
        .iter()
        .map(|b| format!("{:02x}", b))
        .collect::<String>();
    if json_out {
        print_json(&json!({"sha256": hex, "bytes": bytes.len()}))?;
    } else {
        println!("{}", hex);
    }
    Ok(0)
}

pub fn b64_encode(file: Option<&Path>) -> Result<i32> {
    let bytes = read_bytes(file)?;
    println!(
        "{}",
        base64::engine::general_purpose::STANDARD.encode(&bytes)
    );
    Ok(0)
}

pub fn b64_decode(file: Option<&Path>) -> Result<i32> {
    let text = read_text(file)?;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(text.trim())
        .context("invalid base64")?;
    std::io::stdout().write_all(&bytes)?;
    Ok(0)
}

pub fn text_stats(file: Option<&Path>) -> Result<i32> {
    let text = read_text(file)?;
    let v = json!({
        "lines": text.lines().count(),
        "words": text.split_whitespace().count(),
        "chars": text.chars().count(),
        "bytes": text.len(),
    });
    print_json(&v)?;
    Ok(0)
}

fn walk_dir(
    dir: &Path,
    base: &Path,
    max_depth: usize,
    depth: usize,
    out: &mut Vec<String>,
) -> Result<()> {
    if depth > max_depth {
        return Ok(());
    }
    let mut entries: Vec<_> = fs::read_dir(dir)
        .with_context(|| format!("read dir {}", dir.display()))?
        .filter_map(|e| e.ok())
        .collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let p = e.path();
        let rel = p
            .strip_prefix(base)
            .unwrap_or(&p)
            .to_string_lossy()
            .replace('\\', "/");
        out.push(rel);
        if e.file_type().map(|t| t.is_dir()).unwrap_or(false) && depth < max_depth {
            walk_dir(&p, base, max_depth, depth + 1, out)?;
        }
    }
    Ok(())
}

pub fn fs_tree(path: &Path, depth: usize) -> Result<i32> {
    let mut entries = Vec::new();
    walk_dir(path, path, depth, 1, &mut entries)?;
    print_json(&json!({"root": path.display().to_string(), "entries": entries}))?;
    Ok(0)
}

fn glob_match(pattern: &str, text: &str) -> bool {
    fn go(p: &[u8], t: &[u8]) -> bool {
        if p.is_empty() {
            return t.is_empty();
        }
        match p[0] {
            b'*' => go(&p[1..], t) || (!t.is_empty() && go(p, &t[1..])),
            b'?' => !t.is_empty() && go(&p[1..], &t[1..]),
            c => !t.is_empty() && c == t[0] && go(&p[1..], &t[1..]),
        }
    }
    go(pattern.as_bytes(), text.as_bytes())
}

fn find_walk(dir: &Path, pattern: &str, out: &mut Vec<String>) -> Result<()> {
    for e in fs::read_dir(dir).with_context(|| format!("read dir {}", dir.display()))? {
        let e = e?;
        let p = e.path();
        if e.file_type()?.is_dir() {
            find_walk(&p, pattern, out)?;
        } else {
            let name = e.file_name().to_string_lossy().to_string();
            let hit = if pattern.contains('*') || pattern.contains('?') {
                glob_match(pattern, &name)
            } else {
                name.contains(pattern)
            };
            if hit {
                out.push(p.display().to_string());
            }
        }
    }
    Ok(())
}

pub fn fs_find(path: &Path, pattern: &str) -> Result<i32> {
    let mut hits = Vec::new();
    find_walk(path, pattern, &mut hits)?;
    hits.sort();
    print_json(&json!({"root": path.display().to_string(), "pattern": pattern, "matches": hits}))?;
    Ok(0)
}

fn dir_size(path: &Path) -> Result<(u64, u64)> {
    let meta = fs::symlink_metadata(path)?;
    if meta.file_type().is_symlink() {
        // Do not follow symlinks: a loop would fail or inflate the total.
        return Ok((0, 0));
    }
    if meta.is_file() {
        return Ok((meta.len(), 1));
    }
    let mut bytes = 0u64;
    let mut files = 0u64;
    for e in fs::read_dir(path)? {
        let e = e?;
        let (b, f) = dir_size(&e.path())?;
        bytes += b;
        files += f;
    }
    Ok((bytes, files))
}

pub fn fs_size(path: &Path) -> Result<i32> {
    let (bytes, files) = dir_size(path)?;
    print_json(&json!({"path": path.display().to_string(), "bytes": bytes, "files": files}))?;
    Ok(0)
}

pub fn port_check(target: &str, timeout_ms: u64) -> Result<i32> {
    let (host, port) = target
        .rsplit_once(':')
        .ok_or_else(|| anyhow!("expected host:port, got {}", target))?;
    let port: u16 = port.parse().context("invalid port")?;
    let addrs: Vec<_> = (host, port).to_socket_addrs()?.collect();
    if addrs.is_empty() {
        return Err(anyhow!("cannot resolve {}", host));
    }
    let start = Instant::now();
    let timeout = Duration::from_millis(timeout_ms.max(1));
    let mut last_err = None;
    for addr in &addrs {
        let remaining = timeout.saturating_sub(start.elapsed());
        if remaining.is_zero() {
            break;
        }
        match TcpStream::connect_timeout(addr, remaining) {
            Ok(_) => {
                print_json(&json!({
                    "target": target, "open": true,
                    "elapsed_ms": start.elapsed().as_millis() as u64
                }))?;
                return Ok(0);
            }
            Err(e) => last_err = Some(e),
        }
    }
    let error = last_err
        .map(|e| e.to_string())
        .unwrap_or_else(|| "connect timed out".to_string());
    print_json(&json!({
        "target": target, "open": false,
        "elapsed_ms": start.elapsed().as_millis() as u64,
        "error": error
    }))?;
    Ok(1)
}

fn proc_meminfo(key: &str) -> Option<u64> {
    let text = fs::read_to_string("/proc/meminfo").ok()?;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix(key) {
            let rest = rest.trim_start_matches(':').trim();
            let num = rest.split_whitespace().next()?;
            return num.parse().ok();
        }
    }
    None
}

pub fn sys_info() -> Result<i32> {
    let cpu_count = fs::read_to_string("/proc/cpuinfo")
        .map(|s| s.lines().filter(|l| l.starts_with("processor")).count())
        .unwrap_or(0);
    let v = json!({
        "os": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
        "android": is_android(),
        "kernel": fs::read_to_string("/proc/version").unwrap_or_default().trim(),
        "cpus": cpu_count,
        "mem_total_kb": proc_meminfo("MemTotal"),
        "mem_available_kb": proc_meminfo("MemAvailable"),
    });
    print_json(&v)?;
    Ok(0)
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m as u32, d as u32)
}

pub fn iso8601(secs: i64) -> String {
    let days = secs.div_euclid(86400);
    let rem = secs.rem_euclid(86400);
    let (y, m, d) = civil_from_days(days);
    let hh = rem / 3600;
    let mm = (rem % 3600) / 60;
    let ss = rem % 60;
    format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, m, d, hh, mm, ss)
}

pub fn time_now() -> Result<i32> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let secs = now.as_secs() as i64;
    let v = json!({
        "epoch_s": secs,
        "epoch_ms": now.as_millis() as u64,
        "iso8601": iso8601(secs),
    });
    print_json(&v)?;
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn globs() {
        assert!(glob_match("*.rs", "main.rs"));
        assert!(!glob_match("*.rs", "main.py"));
        assert!(glob_match("a?c", "abc"));
    }

    #[test]
    fn iso_format() {
        assert_eq!(iso8601(0), "1970-01-01T00:00:00Z");
        assert_eq!(iso8601(1700000000), "2023-11-14T22:13:20Z");
    }

    #[test]
    fn dir_size_skips_symlinks() {
        let dir = std::env::temp_dir().join(format!("rustkit-size-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("a.txt"), "hello").unwrap();
        std::os::unix::fs::symlink(&dir, dir.join("loop")).unwrap();
        let (bytes, files) = dir_size(&dir).unwrap();
        assert_eq!((bytes, files), (5, 1));
        let _ = fs::remove_dir_all(&dir);
    }
}
