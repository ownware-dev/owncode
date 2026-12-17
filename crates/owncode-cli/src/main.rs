use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use clap::{Parser, Subcommand};
use owncode_core::APP_IDENTIFIER;
use owncode_launcher::{DEFAULT_PROFILE_ID, IsolatedLauncher, default_profile_state_root};
use owncode_protocol::PROTOCOL_VERSION;
use owncode_providers::{ConnectorStatus, builtin_catalog};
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
    println!("Detected tools (passive PATH discovery, zero process launch):");
    let path_var = std::env::var_os("PATH");
    let pathext_var = std::env::var_os("PATHEXT");
    for tool in [
        "git", "gh", "rclone", "claude", "agy", "codex", "gemini", "opencode",
    ] {
        let status =
            discover_tool_passive_with_env(tool, path_var.as_deref(), pathext_var.as_deref())
                .map_or_else(
                    || "not found".to_owned(),
                    |p| format!("installed (unverified version: {})", p.display()),
                );
        println!("  {tool:<10} {status}");
    }

    println!();
    println!("Isolation:");
    let Ok(state_root) = default_profile_state_root(DEFAULT_PROFILE_ID) else {
        println!("  State root:     unavailable (cannot resolve private profile directory)");
        return;
    };
    let launcher = IsolatedLauncher::new(state_root);
    let caps = launcher.probe_host();
    println!(
        "  AppContainer:   {}",
        if caps.hardened_appcontainer_available {
            "available (Hardened AppContainer + Job Object)"
        } else {
            "unavailable on this OS"
        }
    );
    println!(
        "  MXC helper:     {}",
        caps.mxc_helper_path.as_deref().unwrap_or("not found")
    );
    if let Some(probe) = &caps.mxc_probe {
        let tier_text = probe.tier.as_deref().unwrap_or("none");
        let dacl_text = probe
            .needs_dacl_augmentation
            .map_or_else(|| "unknown".to_owned(), |v| v.to_string());
        let qual_text = if caps.mxc_psec_qualified {
            "qualified"
        } else {
            "unqualified"
        };
        println!("  MXC PSEC:       {qual_text} (tier={tier_text}, dacl_augmentation={dacl_text})");
        let telemetry_text = if probe.is_utc_routed || probe.required_collection_eligible {
            "FAILED (Microsoft telemetry routing enabled)"
        } else {
            "verified (zero UTC/Required telemetry routing)"
        };
        println!("  MXC telemetry:  {telemetry_text}");
    } else {
        println!("  MXC PSEC:       unavailable (helper not present or probe failed)");
        println!("  MXC telemetry:  unverified (helper not present)");
    }
}

fn run_providers_list() {
    println!("Built-in Provider Connectors:");
    for cap in builtin_catalog() {
        let mode = match cap.mode {
            owncode_core::ExecutionMode::ApiDirect => "api",
            owncode_core::ExecutionMode::OfficialCli => "cli",
        };
        let status = match cap.status {
            ConnectorStatus::Implemented => "ready",
            ConnectorStatus::Planned => "planned",
        };
        let auto = if cap.supports_automation {
            "yes"
        } else if cap.mode == owncode_core::ExecutionMode::OfficialCli {
            "no (thin client)"
        } else {
            "no (unverified/custom)"
        };
        let cache = if cap.supports_prompt_caching {
            "yes"
        } else {
            "no"
        };
        println!(
            "  - {:<58} status={status:<7} mode={mode:<3} cache={cache:<3} automation={auto}",
            cap.display_name
        );
    }
}

/// Passively discovers `bin` across absolute directories in `PATH` without spawning any process
/// and without consulting relative or current-working-directory entries.
fn discover_tool_passive_with_env(
    bin: &str,
    path_env: Option<&OsStr>,
    pathext_env: Option<&OsStr>,
) -> Option<PathBuf> {
    if bin.is_empty() || bin.contains(['/', '\\']) {
        return None;
    }

    let path_value = path_env?;
    let extensions = resolve_extensions(bin, pathext_env);

    for dir in std::env::split_paths(path_value) {
        if dir.as_os_str().is_empty() || !dir.is_absolute() {
            continue;
        }
        for ext in &extensions {
            let candidate = if ext.is_empty() {
                dir.join(bin)
            } else {
                dir.join(format!("{bin}{ext}"))
            };
            if is_regular_executable_file(&candidate) {
                return Some(candidate);
            }
        }
    }

    None
}

fn resolve_extensions(bin: &str, pathext_env: Option<&OsStr>) -> Vec<String> {
    if !cfg!(windows) {
        return vec![String::new()];
    }

    if Path::new(bin).extension().is_some() {
        return vec![String::new()];
    }

    let mut exts = Vec::new();
    if let Some(raw) = pathext_env {
        for part in raw.to_string_lossy().split(';') {
            let trimmed = part.trim();
            if !trimmed.is_empty() {
                exts.push(trimmed.to_owned());
            }
        }
    }
    if exts.is_empty() {
        exts.extend([
            ".EXE".to_owned(),
            ".CMD".to_owned(),
            ".BAT".to_owned(),
            ".COM".to_owned(),
        ]);
    }
    exts
}

fn is_regular_executable_file(path: &Path) -> bool {
    let Ok(meta) = fs::metadata(path) else {
        return false;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.is_file() && (meta.permissions().mode() & 0o111) != 0
    }
    #[cfg(not(unix))]
    {
        meta.is_file()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use std::ffi::OsString;

    #[test]
    fn passive_discovery_ignores_relative_and_cwd_entries() {
        let tmp = tempfile::tempdir().unwrap();
        let abs_dir = tmp.path().join("bin");
        fs::create_dir_all(&abs_dir).unwrap();

        let tool_name = if cfg!(windows) {
            "fake_tool.exe"
        } else {
            "fake_tool"
        };
        let abs_tool = abs_dir.join(tool_name);
        fs::write(&abs_tool, b"stub").unwrap();

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(&abs_tool).unwrap().permissions();
            perms.set_mode(0o755);
            fs::set_permissions(&abs_tool, perms).unwrap();
        }

        // Relative entry `.` must be skipped even when CWD contains the binary.
        let rel_only = OsString::from(".");
        let found_rel = discover_tool_passive_with_env("fake_tool", Some(&rel_only), None);
        assert!(found_rel.is_none());

        // Absolute entry succeeds without spawning any process.
        let path_list = std::env::join_paths([Path::new("."), abs_dir.as_path()]).unwrap();
        let pathext = OsString::from(".EXE;.CMD");
        let found_abs =
            discover_tool_passive_with_env("fake_tool", Some(&path_list), Some(&pathext));
        if cfg!(windows) {
            assert_eq!(
                found_abs
                    .as_ref()
                    .map(|p| p.to_string_lossy().to_ascii_lowercase()),
                Some(abs_tool.to_string_lossy().to_ascii_lowercase())
            );
        } else {
            assert_eq!(found_abs.as_deref(), Some(abs_tool.as_path()));
        }
    }
}
