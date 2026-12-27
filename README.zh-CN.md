# rustkit

**面向 AI 的 Android Rust 工具包与脚本运行器。**

AI 主流使用 Python、Java、Go，而 Android 上的 Rust 生态比较分散：没有稳定的
CLI 入口，没有可发现的清单，每个小工具都要单独建 Cargo 工程。`rustkit` 补上
这一层：

- 一个二进制，提供 JSON 优先的常用命令；
- 单文件 Rust 脚本的编译与运行（`rustc -O`，不需要 Cargo 工程）；
- `~/.rustkit/manifest.json` 清单，AI 可读取发现脚本；
- 一个 DSH skill，告诉 AI 什么时候、怎么调用。

## 安装

```sh
./install.sh
```

脚本会构建 release 二进制、安装到 `$PREFIX/bin`（默认 `/usr/local/bin`）、
把示例脚本复制到 `~/.rustkit/scripts` 并生成清单。没有写权限时设置
`BIN_DIR=~/.local/bin`。

要求：Rust 1.85+（开发环境 1.100.1），Linux/Android（aarch64 已测）。

## 快速使用

```sh
rustkit doctor            # 环境信息 JSON
rustkit list --json       # 内置命令 + 脚本
rustkit time              # 时间戳 / ISO-8601
rustkit hash file.bin     # SHA-256
echo '{"a":[1,2]}' | rustkit json get 'a[1]'
rustkit fs find . --name '*.rs'
rustkit port 127.0.0.1:3080 --timeout-ms 1000
rustkit new myscript
rustkit run myscript a b
rustkit init
```

## 内置命令

| 命令 | 作用 |
|---|---|
| `doctor` | 环境诊断 JSON |
| `list [--json]` | 内置命令与脚本 |
| `init` | 扫描脚本目录并写 `manifest.json` |
| `run <name\|file.rs> [args...]` | 编译并运行 Rust 脚本 |
| `new <name>` | 从模板创建脚本 |
| `json format\|validate\|get` | JSON 格式化 / 校验 / 路径查询 |
| `hash [file] [--json]` | SHA-256 |
| `b64 encode\|decode` | base64 |
| `text stats` | 行数 / 词数 / 字符数 / 字节数 |
| `fs tree\|find\|size` | 文件系统工具 |
| `port <host:port> [--timeout-ms]` | TCP 端口检测 |
| `sys` | 系统信息（CPU、内存、内核） |
| `time` | epoch 与 ISO-8601 |

命令尽量输出 JSON，AI 可以直接解析。成功退出码 0，失败非 0（`port` 端口关闭
返回 1，`json validate` 非法返回 1）。

脚本退出码：`http_check` 2xx 返回 0，HTTP 错误（4xx/5xx）返回 1，用法/连接/TLS
错误返回 2；`file_scan` 和 `dir_sizes` 遇到读不了的路径返回 1，并在 JSON 里标出
对应条目。

## 脚本

`rustkit run` 接受 `~/.rustkit/scripts/<name>.rs` 里的脚本名，也接受任意
`.rs` 路径。脚本用 `rustc -O` 编译到 `~/.rustkit/cache/<name>-<内容哈希>`，按内容判断是否
需要重编译（不信任 mtime）。

自带示例：

- `hello.rs`：打印参数
- `file_scan.rs`：统计目录文件数和字节数
- `dir_sizes.rs`：顶层目录大小
- `http_check.rs`：纯 HTTP GET 状态检查（无 TLS）

## AI 工作流

1. `rustkit list --json` 发现可用命令和脚本
2. 直接调用内置命令（JSON 输出、稳定退出码）
3. 一次性任务：`rustkit new task`，改 `.rs` 后 `rustkit run task`
4. DSH skill 在 `skills/rustkit/SKILL.md`

## 设计

- 单二进制，依赖少（`clap`、`serde_json`、`sha2`、`base64`、`anyhow`）
- 脚本默认只用 std，离线也能编译
- `RUSTKIT_HOME` 可覆盖 `~/.rustkit`
- 无后台进程、无网络服务、无遥测

## 限制

- `http_check` 和内置命令不做 TLS；HTTPS 请用 `curl`
- 不涉及 APK/Android 框架 API，这是宿主侧 CLI 工具包
- 脚本是单文件的；多文件工程仍用 Cargo

## 许可

MIT。

## 致谢

- **Claude（Anthropic）** — 本仓库的初始代码与文档由 Claude 按维护者要求编写。
- **Za1ethr** — 项目方向、审阅、测试与维护。
