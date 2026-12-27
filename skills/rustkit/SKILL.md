---
name: rustkit
description: 在 Android/本机用 rustkit 做 JSON、哈希、base64、文本统计、文件查找、端口检测、系统信息、时间戳，以及单文件 Rust 脚本的编译运行。AI 直接调用 rustkit 命令，或用 rustkit new/run 写并执行 .rs 脚本。当需要解析/校验 JSON、算 SHA-256、查端口、统计目录、看系统信息，或临时写一个 Rust 小工具时使用。
whenToUse: The agent needs JSON/哈希/base64/文本/文件/端口/系统信息，或要快速编译运行一个单文件 Rust 脚本。
---

# rustkit

位置：通常是 `/usr/local/bin/rustkit`；脚本目录 `~/.rustkit/scripts/`；清单
`~/.rustkit/manifest.json`；缓存 `~/.rustkit/cache/`。

## 先看有什么

```sh
rustkit list --json
rustkit doctor
```

`list --json` 返回 `commands`（内置命令）和 `scripts`（脚本清单）。

## 内置命令

```sh
rustkit json format file.json          # 格式化（省略 file 读 stdin）
rustkit json validate file.json        # 合法返回 0，非法返回 1
echo '{"a":{"b":[10,20]}}' | rustkit json get 'a.b[1]'
rustkit hash file.bin                  # SHA-256 hex
rustkit hash file.bin --json
rustkit b64 encode file                # base64
rustkit b64 decode file
rustkit text stats file                # lines/words/chars/bytes JSON
rustkit fs tree . --depth 2            # JSON 路径列表
rustkit fs find . --name '*.rs'
rustkit fs size .
rustkit port 127.0.0.1:3080 --timeout-ms 1000
rustkit sys                            # cpus/mem/kernel JSON
rustkit time                           # epoch_s/epoch_ms/iso8601
```

## 写并运行脚本

```sh
rustkit new mytool
# 编辑 ~/.rustkit/scripts/mytool.rs
rustkit run mytool arg1 arg2
```

`rustkit run` 也可以直接跑任意路径的 `.rs`：

```sh
rustkit run ./scratch.rs
```

脚本用 `rustc -O` 编译到 `~/.rustkit/cache/<name>`，源文件变化才重编译。默认只
用 `std`，避免离线环境下拉不到依赖；需要第三方 crate 时改用 Cargo 工程。

## 注意

- 命令输出 JSON，退出码 0 成功、非 0 失败。
- `http_check`：2xx → 0，4xx/5xx → 1，用法/连接/TLS 错误 → 2。
- `file_scan` / `dir_sizes`：读不了的路径会返回 1 并在 JSON 里标记。
- 不做 TLS；HTTPS 请求请用 `curl`。
- 脚本缓存按内容哈希（不是 mtime），改文件内容就会重编译。
- 修改/新增脚本后可运行 `rustkit init` 刷新清单。
