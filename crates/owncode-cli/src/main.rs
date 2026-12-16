use std::process::Command;

use clap::{Parser, Subcommand};
use owncode_core::APP_IDENTIFIER;
use owncode_protocol::PROTOCOL_VERSION;
use owncode_providers::builtin_catalog;
use owncode_voice::cpu_supports_avx2;

#[derive(Debug, Parser)]
#[command(
    name = "owncode",
    version,
    about = "OwnCode — Own your code, your models, and your machine."
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Inspect local environment, CPU capabilities, and installed tools/CLIs.
    Doctor,
    /// Manage and inspect configured model/agent providers.
    Providers {
        #[command(subcommand)]
        action: ProvidersAction,
    },
}

#[derive(Debug, Subcommand)]
enum ProvidersAction {
    /// List built-in provider connectors and their capabilities.
    List,
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Doctor => run_doctor(),
        Commands::Providers {
            action: ProvidersAction::List,
        } => run_providers_list(),
    }
}

fn run_doctor() {
    println!("OwnCode Doctor");
    println!("==============");
    println!("Version:          {}", env!("CARGO_PKG_VERSION"));
    println!("App ID:           {APP_IDENTIFIER}");
    println!("IPC Protocol:     v{PROTOCOL_VERSION}");
    println!(
        "OS / Arch:        {} / {}",
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    println!(
        "CPU AVX2:         {}",
        if cpu_supports_avx2() {
            "yes"
        } else {
            "no (will select non-AVX2 local STT builds)"
        }
    );
    println!();
    println!("Detected tools:");
    for tool in [
        "git", "gh", "rclone", "claude", "agy", "codex", "gemini", "opencode",
    ] {
        let status = detect_tool(tool).unwrap_or_else(|| "not found".to_owned());
        println!("  {tool:<10} {status}");
    }
}

fn run_providers_list() {
    println!("Built-in Provider Connectors:");
    for cap in builtin_catalog() {
        let mode = match cap.mode {
            owncode_core::ExecutionMode::ApiDirect => "api",
            owncode_core::ExecutionMode::OfficialCli => "cli",
        };
        let auto = if cap.supports_automation {
            "yes"
        } else {
            "no (thin client)"
        };
        let cache = if cap.supports_prompt_caching {
            "yes"
        } else {
            "no"
        };
        println!(
            "  - {:<62} mode={mode:<3} cache={cache:<3} automation={auto}",
            cap.display_name
        );
    }
}

fn detect_tool(bin: &str) -> Option<String> {
    let mut cmd = Command::new(bin);
    cmd.arg("--version");
    let output = cmd.output().ok()?;
    if !output.status.success() {
        return Some(format!("installed (exit {})", output.status));
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let first = text.lines().next().map(str::trim).filter(|s| !s.is_empty());
    Some(first.unwrap_or("installed").to_owned())
}
