use clap::{Parser, Subcommand};
use std::path::PathBuf;

mod commands;
mod manifest;
mod paths;
mod script;
mod util;

#[derive(Parser)]
#[command(
    name = "rustkit",
    version,
    about = "AI-ready Rust toolkit and script runner for Android"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Print environment diagnostics as JSON.
    Doctor,
    /// Rescan the scripts directory and write manifest.json.
    Init,
    /// List built-in commands and scripts.
    List {
        #[arg(long)]
        json: bool,
    },
    /// Compile and run a Rust script by name or path.
    Run {
        script: String,
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Create a new Rust script from the template.
    New { name: String },
    /// JSON utilities.
    Json {
        #[command(subcommand)]
        cmd: JsonCmd,
    },
    /// SHA-256 of a file or stdin.
    Hash {
        file: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Base64 encode/decode.
    #[command(name = "b64")]
    B64 {
        #[command(subcommand)]
        cmd: B64Cmd,
    },
    /// Text statistics.
    Text {
        #[command(subcommand)]
        cmd: TextCmd,
    },
    /// Filesystem helpers.
    Fs {
        #[command(subcommand)]
        cmd: FsCmd,
    },
    /// TCP port check.
    Port {
        target: String,
        #[arg(long, default_value_t = 3000)]
        timeout_ms: u64,
    },
    /// System information as JSON.
    Sys,
    /// Current time (epoch and ISO-8601).
    Time,
}

#[derive(Subcommand)]
enum JsonCmd {
    /// Pretty-print JSON.
    Format { file: Option<PathBuf> },
    /// Check whether input is valid JSON.
    Validate { file: Option<PathBuf> },
    /// Extract a value by path (e.g. `a.b[0].c`).
    Get { path: String, file: Option<PathBuf> },
}

#[derive(Subcommand)]
enum B64Cmd {
    Encode { file: Option<PathBuf> },
    Decode { file: Option<PathBuf> },
}

#[derive(Subcommand)]
enum TextCmd {
    Stats { file: Option<PathBuf> },
}

#[derive(Subcommand)]
enum FsCmd {
    Tree {
        path: PathBuf,
        #[arg(long, default_value_t = 2)]
        depth: usize,
    },
    Find {
        path: PathBuf,
        #[arg(long)]
        name: String,
    },
    Size {
        path: PathBuf,
    },
}

fn main() {
    let cli = Cli::parse();
    let code = match run(cli) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {:#}", e);
            1
        }
    };
    std::process::exit(code);
}

fn run(cli: Cli) -> anyhow::Result<i32> {
    match cli.cmd {
        Cmd::Doctor => commands::doctor(),
        Cmd::Init => commands::init_scripts(),
        Cmd::List { json } => commands::list(json),
        Cmd::Run { script, args } => script::run_script(&script, &args),
        Cmd::New { name } => commands::new_script(&name),
        Cmd::Json { cmd } => match cmd {
            JsonCmd::Format { file } => commands::json_format(file.as_deref()),
            JsonCmd::Validate { file } => commands::json_validate(file.as_deref()),
            JsonCmd::Get { path, file } => commands::json_get_cmd(&path, file.as_deref()),
        },
        Cmd::Hash { file, json } => commands::hash(file.as_deref(), json),
        Cmd::B64 { cmd } => match cmd {
            B64Cmd::Encode { file } => commands::b64_encode(file.as_deref()),
            B64Cmd::Decode { file } => commands::b64_decode(file.as_deref()),
        },
        Cmd::Text { cmd } => match cmd {
            TextCmd::Stats { file } => commands::text_stats(file.as_deref()),
        },
        Cmd::Fs { cmd } => match cmd {
            FsCmd::Tree { path, depth } => commands::fs_tree(&path, depth),
            FsCmd::Find { path, name } => commands::fs_find(&path, &name),
            FsCmd::Size { path } => commands::fs_size(&path),
        },
        Cmd::Port { target, timeout_ms } => commands::port_check(&target, timeout_ms),
        Cmd::Sys => commands::sys_info(),
        Cmd::Time => commands::time_now(),
    }
}
