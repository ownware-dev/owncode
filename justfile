set windows-shell := ["powershell.exe", "-NoLogo", "-Command"]

# Show available recipes
default:
    @just --list

# Fast compile check for the core Rust workspace (excluding desktop GUI shell)
check:
    cargo check --workspace --exclude owncode-desktop

# Full compile check including the Tauri desktop app
check-all:
    cargo check --workspace

# Check formatting across Rust and frontend
fmt:
    cargo fmt --all -- --check
    pnpm lint

# Run strict Clippy across all workspace crates
clippy:
    cargo clippy --workspace --all-targets -- -D warnings

# Run all Rust unit tests
test-rs:
    cargo test --workspace --exclude owncode-desktop

# Export TypeScript IPC types from crates/owncode-protocol via ts-rs
types:
    cargo test -p owncode-protocol export_bindings

# Audit third-party licenses and known vulnerabilities
security:
    cargo deny check
    cargo audit

# Run frontend checks (Biome, TypeScript, Vite production build)
web-check:
    pnpm lint
    pnpm typecheck
    pnpm build:web

# Run full local verification suite
verify: fmt clippy test-rs web-check

# Run the OwnCode CLI
cli *ARGS:
    cargo run -p owncode-cli -- {{ARGS}}

# Launch the desktop app in development mode
dev:
    cargo tauri dev
