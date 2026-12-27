//! Small shared helpers.
use anyhow::{Context, Result};
use std::fs;
use std::io::{self, Read};
use std::path::Path;

pub fn read_bytes(file: Option<&Path>) -> Result<Vec<u8>> {
    match file {
        Some(p) => fs::read(p).with_context(|| format!("read {}", p.display())),
        None => {
            let mut buf = Vec::new();
            io::stdin().read_to_end(&mut buf).context("read stdin")?;
            Ok(buf)
        }
    }
}

pub fn read_text(file: Option<&Path>) -> Result<String> {
    let bytes = read_bytes(file)?;
    String::from_utf8(bytes).context("input is not valid UTF-8")
}

pub fn print_json<T: serde::Serialize>(value: &T) -> Result<()> {
    println!("{}", serde_json::to_string_pretty(value)?);
    Ok(())
}

/// Extract a value from JSON using a simple path: `a.b[0].c`.
pub fn json_get<'a>(value: &'a serde_json::Value, path: &str) -> Option<&'a serde_json::Value> {
    let mut cur = value;
    let mut rest = path.trim();
    while !rest.is_empty() {
        if let Some(stripped) = rest.strip_prefix('[') {
            let end = stripped.find(']')?;
            let idx: usize = stripped[..end].parse().ok()?;
            cur = cur.as_array()?.get(idx)?;
            rest = &stripped[end + 1..];
            rest = rest.strip_prefix('.').unwrap_or(rest);
        } else {
            let end = rest.find(['.', '[']).unwrap_or(rest.len());
            let key = &rest[..end];
            if key.is_empty() {
                return None;
            }
            cur = cur.get(key)?;
            rest = &rest[end..];
            rest = rest.strip_prefix('.').unwrap_or(rest);
        }
    }
    Some(cur)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_paths() {
        let v = serde_json::json!({"a": {"b": [10, 20]}, "c": 3});
        assert_eq!(json_get(&v, "a.b[1]"), Some(&serde_json::json!(20)));
        assert_eq!(json_get(&v, "c"), Some(&serde_json::json!(3)));
        assert_eq!(json_get(&v, "a.b[2]"), None);
    }
}
