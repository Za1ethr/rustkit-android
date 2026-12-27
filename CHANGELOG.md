# Changelog

## 0.1.2

- `port`: try every resolved address for a host within one timeout budget, so
  `localhost` works when it resolves to `::1` first but the server listens on
  `127.0.0.1`.
- `fs size`: do not follow symlinks; a symlink loop no longer fails with
  `Too many levels of symbolic links` (and linked directories are not
  double-counted).
- `doctor`: report cargo from `~/.cargo/bin/cargo` when present, matching the
  toolchain `run` uses instead of whatever `cargo` happens to be on `PATH`.

## 0.1.1

- `http_check`: proper exit codes (0/1/2), binary-safe response reading,
  explicit TLS-unsupported error, header/body split.
- `file_scan`: non-zero exit and JSON error on unreadable/missing directories.
- `dir_sizes`: JSON output with per-entry error markers (broken symlinks,
  unreadable paths, depth limit).
- Script cache keyed by source content hash instead of mtime.

## 0.1.0

- Initial release: `doctor`, `init`, `list`, `run`, `new`, `json`, `hash`,
  `b64`, `text`, `fs`, `port`, `sys`, `time`.
- Single-file Rust script runner with cache.
- Manifest + DSH skill.
