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
    cargo test -p owncode-desktop --lib

# Export TypeScript IPC types from crates/owncode-protocol via ts-rs
types:
    cargo test -p owncode-protocol export_bindings

# Audit third-party licenses and known vulnerabilities
security:
    cargo deny check
    cargo audit

# Run frontend checks (Biome, TypeScript, tests, Vite production build)
web-check:
    pnpm lint
    pnpm typecheck
    pnpm test:web
    pnpm build:web

# Run full local verification suite
verify: fmt clippy test-rs web-check

# Run the OwnCode CLI
cli *ARGS:
    cargo run -p owncode-cli -- {{ARGS}}

# Check the isolated MXC adapter crate
mxc-check:
    Set-Location crates/owncode-mxc; $env:MXC_TELEMETRY_COMPONENT_PATH=""; cargo check

# Run strict Clippy on the isolated MXC adapter crate
mxc-clippy:
    Set-Location crates/owncode-mxc; $env:MXC_TELEMETRY_COMPONENT_PATH=""; cargo clippy --all-targets -- -D warnings

# Run unit tests for the isolated MXC adapter crate
mxc-test:
    Set-Location crates/owncode-mxc; $env:MXC_TELEMETRY_COMPONENT_PATH=""; cargo test

# Build release owncode-mxc-helper with Microsoft telemetry routing forcibly disabled
mxc-build:
    Set-Location crates/owncode-mxc; $env:MXC_TELEMETRY_COMPONENT_PATH=""; cargo build --release

# Audit the release owncode-mxc-helper binary for zero Microsoft telemetry routing
mxc-audit: mxc-build
    crates/owncode-mxc/target/release/owncode-mxc-helper.exe --probe

# Run the Gate I2 isolation integration test suite against Hardened AppContainer and MXC
gate-i2: mxc-build
    cargo build -p owncode-launcher --example i2_probe
    $env:OWNCODE_MXC_HELPER_PATH="$PWD/crates/owncode-mxc/target/release/owncode-mxc-helper.exe"; cargo test -p owncode-launcher --test gate_i2 -- --nocapture

# Launch the desktop app in development mode
dev:
    cargo tauri dev

# Run workspace checks gently in the background (BELOW_NORMAL priority, jobs=4)
bg-check *ARGS:
    python scripts/run_bg.py -- cargo check --workspace --exclude owncode-desktop {{ARGS}}

# Run Rust tests via cargo-nextest gently in the background
bg-test *ARGS:
    python scripts/run_bg.py -- cargo nextest run --locked --offline {{ARGS}}

# Run strict Clippy gently in the background
bg-clippy *ARGS:
    python scripts/run_bg.py -- cargo clippy --locked --offline --all-targets {{ARGS}} -- -D warnings

# Run a GUI/window test on a disposable hidden Windows desktop without stealing focus
ui-test-hidden *ARGS:
    python scripts/hidden_desktop.py {{ARGS}}
