//! http_check — plain HTTP GET status check (no TLS). Exit 0 on 2xx, 1 on HTTP error, 2 on connection/usage error.
use std::io::{Read, Write};
use std::net::TcpStream;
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

fn fail(url: &str, msg: &str, code: i32) -> ! {
    println!(
        "{{\"url\":\"{}\",\"ok\":false,\"error\":\"{}\"}}",
        esc(url),
        esc(msg)
    );
    exit(code);
}

fn main() {
    let url = match std::env::args().nth(1) {
        Some(u) => u,
        None => fail("", "usage: http_check http://host:port/path", 2),
    };
    if url.starts_with("https://") {
        fail(&url, "TLS is not supported; use curl for https", 2);
    }
    let rest = match url.strip_prefix("http://") {
        Some(r) => r,
        None => fail(&url, "unsupported URL scheme (only http://)", 2),
    };
    let (hostport, path) = match rest.split_once('/') {
        Some((h, p)) => (h, format!("/{}", p)),
        None => (rest, "/".to_string()),
    };
    if hostport.is_empty() {
        fail(&url, "missing host", 2);
    }
    let (host, port) = match hostport.rsplit_once(':') {
        Some((h, p)) => match p.parse::<u16>() {
            Ok(n) => (h, n),
            Err(_) => fail(&url, "invalid port", 2),
        },
        None => (hostport, 80),
    };
    let mut s = match TcpStream::connect((host, port)) {
        Ok(s) => s,
        Err(e) => fail(&url, &format!("connect failed: {}", e), 2),
    };
    let req = format!(
        "GET {} HTTP/1.0\r\nHost: {}\r\nConnection: close\r\n\r\n",
        path, host
    );
    if let Err(e) = s.write_all(req.as_bytes()) {
        fail(&url, &format!("write failed: {}", e), 2);
    }
    let mut buf = Vec::new();
    if let Err(e) = s.read_to_end(&mut buf) {
        fail(&url, &format!("read failed: {}", e), 2);
    }
    let header_end = buf
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .map(|i| i + 4)
        .unwrap_or(buf.len());
    let head = String::from_utf8_lossy(&buf[..header_end]);
    let status = head.lines().next().unwrap_or("").trim().to_string();
    let code = status
        .split_whitespace()
        .nth(1)
        .and_then(|c| c.parse::<u16>().ok());
    let body_bytes = buf.len().saturating_sub(header_end);
    let ok = code.map(|c| (200..300).contains(&c)).unwrap_or(false);
    println!(
        "{{\"url\":\"{}\",\"ok\":{},\"status\":\"{}\",\"code\":{},\"bytes\":{}}}",
        esc(&url),
        ok,
        esc(&status),
        code.map(|c| c.to_string()).unwrap_or_else(|| "null".to_string()),
        body_bytes
    );
    exit(if ok { 0 } else { 1 });
}
