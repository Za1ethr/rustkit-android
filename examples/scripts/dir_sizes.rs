//! dir_sizes — top-level entries of a directory, largest first, as JSON. Marks unreadable entries.
use std::fs;
use std::path::Path;
use std::process::exit;

fn esc(x: &str) -> String {
    let mut out = String::with_capacity(x.len());
    for c in x.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// Returns (bytes, first error). On failure the byte count is whatever was
/// counted before the error, so a sibling that fails does not zero out the rest.
fn size(p: &Path, depth: usize) -> (u64, Option<String>) {
    if depth > 64 {
        return (0, Some("depth limit exceeded".to_string()));
    }
    let meta = match fs::symlink_metadata(p) {
        Ok(m) => m,
        Err(e) => return (0, Some(format!("{}: {}", p.display(), e))),
    };
    if meta.file_type().is_symlink() {
        return match fs::metadata(p) {
            Ok(target) if target.is_dir() => {
                (0, Some("symlink to directory not followed".to_string()))
            }
            Ok(target) => (target.len(), None),
            Err(e) => (0, Some(format!("broken symlink: {}", e))),
        };
    }
    if meta.is_file() {
        return (meta.len(), None);
    }
    if meta.is_dir() {
        let rd = match fs::read_dir(p) {
            Ok(rd) => rd,
            Err(e) => return (0, Some(format!("{}: {}", p.display(), e))),
        };
        let mut total = 0u64;
        let mut err: Option<String> = None;
        for e in rd {
            let entry = match e {
                Ok(e) => e,
                Err(e) => {
                    if err.is_none() {
                        err = Some(format!("{}: {}", p.display(), e));
                    }
                    continue;
                }
            };
            let (bytes, child_err) = size(&entry.path(), depth + 1);
            total = total.saturating_add(bytes);
            if err.is_none() {
                err = child_err;
            }
        }
        return (total, err);
    }
    (meta.len(), None)
}

fn main() {
    let root = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    let mut rows: Vec<(u64, String, Option<String>)> = Vec::new();
    let mut errors = 0u64;
    match fs::read_dir(&root) {
        Ok(rd) => {
            for e in rd {
                let entry = match e {
                    Ok(e) => e,
                    Err(err) => {
                        errors += 1;
                        rows.push((0, root.clone(), Some(format!("{}: {}", root, err))));
                        continue;
                    }
                };
                let p = entry.path();
                let path = p.display().to_string();
                let (bytes, err) = size(&p, 0);
                if err.is_some() {
                    errors += 1;
                }
                rows.push((bytes, path, err));
            }
        }
        Err(e) => {
            println!(
                "{{\"root\":\"{}\",\"ok\":false,\"error\":\"{}\"}}",
                esc(&root),
                esc(&e.to_string())
            );
            exit(1);
        }
    }
    rows.sort_by(|a, b| b.0.cmp(&a.0));
    let entries: Vec<String> = rows
        .iter()
        .map(|(bytes, path, err)| match err {
            Some(e) => format!(
                "{{\"bytes\":{},\"path\":\"{}\",\"error\":\"{}\"}}",
                bytes,
                esc(path),
                esc(e)
            ),
            None => format!("{{\"bytes\":{},\"path\":\"{}\"}}", bytes, esc(path)),
        })
        .collect();
    println!(
        "{{\"root\":\"{}\",\"ok\":{},\"errors\":{},\"entries\":[{}]}}",
        esc(&root),
        errors == 0,
        errors,
        entries.join(",")
    );
    exit(if errors == 0 { 0 } else { 1 });
}
