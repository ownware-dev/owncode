---
name: add-provider
description: Step-by-step guide to add a new direct LLM API adapter or official CLI/ACP adapter under crates/owncode-providers.
---

# Add a Provider Adapter

1. Check provider Terms of Service first: never extract or proxy consumer OAuth tokens.
2. Add or reuse the matching `ProviderId` / `ExecutionMode` variant in `crates/owncode-core`.
3. Implement the adapter under `crates/owncode-providers/src/api/` (for official HTTP/SSE APIs with `rustls`) or `crates/owncode-providers/src/cli/` (prefer the generic ACP client whenever the CLI supports ACP).
4. Map all streamed outputs, tool calls, permission requests, usage metrics, and errors into `owncode_core::AgentEvent` with zero hidden prompt injection.
5. For direct APIs, place stable prefixes (system prompt, `AGENTS.md`, tool schemas) first to maximize provider prompt caching.
6. Add deterministic offline tests using recorded/mocked SSE or NDJSON fixtures (no live network calls in `cargo test`).
7. Wire health checks into `owncode doctor` and regenerate TypeScript bindings with `just types` if `owncode-protocol` changed.
8. Run `just verify`.
