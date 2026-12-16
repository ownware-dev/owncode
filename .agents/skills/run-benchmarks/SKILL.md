---
name: run-benchmarks
description: Measure and record CLI startup, desktop idle RSS, and build footprint benchmarks reproducibly.
---

# Run OwnCode Benchmarks

1. Build release binaries: `cargo build --release -p owncode-cli -p owncode-daemon`.
2. Record hardware and OS specs (CPU model, AVX2 support, RAM, OS build, Rust version).
3. Benchmark CLI cold start with `hyperfine`:
   ```bash
   hyperfine --warmup 5 "target/release/owncode --version" "target/release/owncode doctor"
   ```
4. Measure binary sizes in bytes/MB (`target/release/owncode*`).
5. When benchmarking the desktop app, measure cold start to first interactive frame, idle RSS (MB), 1,000-message loaded RSS (MB), and streaming frame time (p95 ms) without DevTools attached.
6. Compare against the targets in `docs/adr/` and the previous release baseline; flag regressions > 10% (or > 15% RSS).
