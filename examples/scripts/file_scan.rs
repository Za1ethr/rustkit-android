//! file_scan — count files and bytes under a directory (default: .). Exits non-zero on read errors.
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

fn walk(p: &Path, files: &mut u64, bytes: &mut u64, errors: &mut u64) -> Result<(), String> {
    let rd = fs::read_dir(p).map_err(|e| format!("{}: {}", p.display(), e))?;
    for e in rd {
        let e = e.map_err(|e| format!("{}: {}", p.display(), e))?;
        let q = e.path();
        let meta = match e.metadata() {
            Ok(m) => m,
            Err(err) => {
                *errors += 1;
                eprintln!("skip {}: {}", q.display(), err);
                continue;
            }
        };
        if meta.is_dir() {
            walk(&q, files, bytes, errors)?;
        } else if meta.is_file() {
            *files += 1;
            *bytes += meta.len();
        }
    }
    Ok(())
}

fn main() {
    let root = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    let (mut files, mut bytes, mut errors) = (0u64, 0u64, 0u64);
    match walk(Path::new(&root), &mut files, &mut bytes, &mut errors) {
        Ok(()) => {
            let escaped = esc(&root);
            println!(
                "{{\"root\":\"{}\",\"ok\":{},\"files\":{},\"bytes\":{},\"errors\":{}}}",
                escaped,
                errors == 0,
                files,
                bytes,
                errors
            );
            exit(if errors == 0 { 0 } else { 1 });
        }
        Err(e) => {
            let escaped = esc(&root);
            let msg = esc(&e);
            println!(
                "{{\"root\":\"{}\",\"ok\":false,\"error\":\"{}\"}}",
                escaped, msg
            );
            exit(1);
        }
    }
}
