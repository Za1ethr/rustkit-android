# rustkit

**AI-ready Rust toolkit and script runner for Android.**

AI agents are fluent in Python, Java and Go, but the Rust toolchain on Android
is fragmented: no stable CLI surface, no manifest of what is available, and
every helper script needs its own Cargo project. `rustkit` closes that gap:

- one small binary with JSON-first commands for the tasks AI agents do all day;
- a script runner that compiles and executes single-file Rust scripts with
  `rustc`, no Cargo project required;
- a manifest (`~/.rustkit/manifest.json`) that an agent can read to discover
  available scripts;
- a skill file so an agent knows exactly when and how to call it.

## Install

```sh
./install.sh
```

The script builds the release binary, installs it to `$PREFIX/bin` (default
`/usr/local/bin`), copies the example scripts to `~/.rustkit/scripts`, and
writes the manifest. Set `BIN_DIR=~/.local/bin` if you cannot write to
`/usr/local`.

Requirements: Rust 1.85+ (built with 1.100.1), Linux/Android (aarch64 tested).

## Quick start

```sh
rustkit doctor            # environment JSON (rustc, Android, paths)
rustkit list --json       # built-in commands + scripts
rustkit time              # epoch / ISO-8601
rustkit hash file.bin     # SHA-256
echo '{"a":[1,2]}' | rustkit json get 'a[1]'
rustkit fs find . --name '*.rs'
rustkit port 127.0.0.1:3080 --timeout-ms 1000
rustkit new myscript      # create ~/.rustkit/scripts/myscript.rs
rustkit run myscript a b  # compile + run
rustkit init              # rescan scripts and rewrite manifest.json
```

## Built-in commands

| Command | Purpose |
|---|---|
| `doctor` | environment diagnostics as JSON |
| `list [--json]` | built-in commands and scripts |
| `init` | rescan scripts directory, write `manifest.json` |
| `run <name\|file.rs> [args...]` | compile and run a Rust script |
| `new <name>` | create a script from the template |
| `json format\|validate\|get` | JSON pretty-print / validate / path query |
| `hash [file] [--json]` | SHA-256 of file or stdin |
| `b64 encode\|decode` | base64 |
| `text stats` | lines / words / chars / bytes |
| `fs tree\|find\|size` | filesystem helpers |
| `port <host:port> [--timeout-ms]` | TCP port check |
| `sys` | system info (cpus, memory, kernel) |
| `time` | epoch seconds/millis and ISO-8601 |

All commands print JSON where practical, so an agent can parse results
directly. Exit code is 0 on success and non-zero on failure (`port` returns 1
when closed, `json validate` returns 1 when invalid).

Script exit codes: `http_check` returns 0 on 2xx, 1 on HTTP errors (4xx/5xx),
2 on usage/connection/TLS errors; `file_scan` and `dir_sizes` return 1 when a
path cannot be read and mark the entry in their JSON output.

## Scripts

`rustkit run` accepts either a script name from `~/.rustkit/scripts/<name>.rs`
or a path to any `.rs` file. Scripts are compiled with `rustc -O` into
`~/.rustkit/cache/<name>-<content-hash>` and reused until the source content
changes (mtime is not trusted).

Example scripts shipped in `examples/scripts`:

- `hello.rs` — print arguments
- `file_scan.rs` — count files/bytes under a directory
- `dir_sizes.rs` — top-level directory sizes
- `http_check.rs` — plain HTTP GET status check (no TLS)

## AI workflow

1. `rustkit list --json` to discover commands and scripts.
2. Call built-ins directly (JSON output, stable exit codes).
3. For a one-off task, `rustkit new task` then edit the `.rs` file and
   `rustkit run task`.
4. The DSH skill in `skills/rustkit/SKILL.md` documents the same workflow for
   agents.

## Design

- Single binary, small dependency set (`clap`, `serde_json`, `sha2`, `base64`,
  `anyhow`).
- Scripts default to std-only, so they compile on any Android Rust install
  without network access.
- `RUSTKIT_HOME` overrides `~/.rustkit`.
- No background process, no network service, no telemetry.

## Limitations

- `http_check` and the built-ins do not do TLS; use `curl` for HTTPS.
- No APK/Android-framework APIs; this is a host-side CLI toolkit.
- Scripts are single-file; multi-file projects still use Cargo.

## License

MIT.

## Credits

- **Claude (Anthropic)** — the initial code and documentation in this repository
  were written by Claude under the maintainer's direction.
- **Za1ethr** — project direction, review, testing and maintenance.
