---
trigger: model_decision
description: Apply when reading, creating, or modifying Rust crates, Cargo.toml files, IPC protocol types, or OS process/window code.
---

# Rust Backend Guidelines

* Respect `[workspace.lints]`: `unsafe_code = "deny"`, `clippy::unwrap_used = "deny"`, `clippy::expect_used = "deny"` in library crates (tests may use `#[allow(clippy::unwrap_used, clippy::expect_used)]` or return `Result`).
* Keep `owncode-core` 100% pure (no network, process, SQLite, or filesystem I/O).
* Use `thiserror` for structured errors in library crates and `anyhow` only in `owncode-cli` and `owncode-daemon`.
* When changing any type in `owncode-protocol`, bump `PROTOCOL_VERSION` on breaking changes and run `just types` to update `apps/desktop/src/lib/generated/`.
* Windows process safety: spawn background child processes with `CREATE_NO_WINDOW` (`0x08000000`), force UTF-8 where applicable, attach to a Win32 Job Object (`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`), and avoid leaving orphan pipe handles open.
* Unix process safety: spawn in a dedicated process group (`process_group(0)`) and terminate the group on cancellation.
* File editing tools must preserve existing `CRLF` vs `LF` line endings and UTF-8 BOM, ignore binary files and files > 5 MB, and normalize Windows path separators safely.
* Never assume AVX2 support in prebuilt native code; always guard with `is_x86_feature_detected!("avx2")` and keep the main binary free of heavy C/C++ build dependencies.
