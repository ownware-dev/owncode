# ADR-0002: ACP Protocol Adoption and Provider ToS Boundary

* **Date:** 2026-12-15
* **Status:** Accepted

## Context
Users want to work with both official subscription-backed CLIs (Claude Code, Codex CLI, Gemini CLI, Antigravity `agy`) and direct API keys (Anthropic, Google Gemini, OpenAI, xAI/Grok, OpenRouter, Ollama, custom endpoints). However, provider Terms of Service restrict extracting, proxying, or automating consumer OAuth tokens inside third-party harnesses — risking sudden account suspension.

## Decision
1. Adopt the **Agent Client Protocol (ACP)** (JSON-RPC 2.0 over stdio) as the standard bridge for compatible official CLIs (e.g., `gemini --acp`, `agy acp`), alongside dedicated official CLI adapters where needed (Claude Code, Codex).
2. Enforce a strict architectural boundary between **Official CLI (thin client)** and **Direct API** modes:
   * OwnCode **never** reads, decrypts, proxies, or spoofs internal consumer OAuth credentials from third-party CLIs.
   * Official CLIs execute as transparent thin clients with zero hidden system-prompt injection.
   * Scheduled autonomous loops, hooks that re-prompt unattended, and automatic cross-model context replay run **exclusively** on direct official API keys (with prompt-cache-friendly prefixes).
3. Implement three direct API adapters covering the ecosystem: native **Anthropic**, native **Google Gemini**, and generic **OpenAI-compatible**.

## Consequences
* **Positive:** Protects users from account bans; avoids maintaining brittle screen-scrapers for every CLI; enables full prompt transparency and 50–90% API cost savings via prompt caching.
* **Negative:** Users cannot run unattended cron automations against consumer subscription CLIs; those require API keys.

## Alternatives Considered
* **Scraping/proxying local OAuth tokens (`sub2api`):** Rejected due to explicit ToS violations, fragility, and user account risk.
* **CLI-only wrapper (no direct API engine):** Rejected because it leaves out prompt caching, custom endpoints, local Ollama models, and compliant background automations.
