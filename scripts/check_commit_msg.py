"""Reject AI attribution trailers and model/tool credits in commit messages and PR text."""

from __future__ import annotations

import argparse
import re
import subprocess
import sys
from pathlib import Path

FORBIDDEN_PATTERNS: tuple[tuple[str, re.Pattern[str]], ...] = (
    (
        "AI co-author trailer",
        re.compile(
            r"^\s*co-authored-by\s*:.*\b("
            r"ai|aider|anthropic|antigravity|bot|chatgpt|claude|codex|"
            r"copilot|cursor|deepmind|devin|gemini|gpt|llm|openai|windsurf"
            r")\b",
            re.IGNORECASE | re.MULTILINE,
        ),
    ),
    (
        "AI noreply trailer",
        re.compile(
            r"^\s*(?:co-authored-by|signed-off-by)\s*:.*noreply@(?:anthropic|openai|users\.noreply\.github\.com.*\[bot\])",
            re.IGNORECASE | re.MULTILINE,
        ),
    ),
    (
        "AI generation credit",
        re.compile(
            r"\b(?:generated\s+(?:by|with)|assisted-by|ai[- ]generated|ai[- ]assisted)\b",
            re.IGNORECASE,
        ),
    ),
    (
        "AI assistant/product credit",
        re.compile(
            r"\b(?:claude\s+code|github\s+copilot|openai\s+codex|chatgpt|antigravity)\b",
            re.IGNORECASE,
        ),
    ),
    ("robot attribution marker", re.compile(r"\U0001f916")),
)


def strip_git_comments(raw: str) -> str:
    return "\n".join(line for line in raw.splitlines() if not line.startswith("#"))


def find_violations(text: str) -> list[str]:
    hits: list[str] = []
    for label, pattern in FORBIDDEN_PATTERNS:
        if pattern.search(text):
            hits.append(label)
    return hits


def validate_text(text: str, label: str) -> int:
    violations = find_violations(text)
    if violations:
        joined = ", ".join(violations)
        print(f"error: {label} contains forbidden attribution ({joined})", file=sys.stderr)
        return 1
    return 0


def validate_range(rev_range: str) -> int:
    proc = subprocess.run(
        ["git", "rev-list", rev_range],
        capture_output=True,
        text=True,
        encoding="utf-8",
        check=False,
    )
    if proc.returncode != 0:
        print(proc.stderr.strip() or f"error: invalid git range {rev_range}", file=sys.stderr)
        return 1

    commits = [line.strip() for line in proc.stdout.splitlines() if line.strip()]
    for sha in commits:
        msg = subprocess.run(
            ["git", "log", "-1", "--format=%B", sha],
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=True,
        ).stdout
        if validate_text(msg, f"commit {sha[:12]}") != 0:
            return 1
    return 0


def run_self_test() -> int:
    valid_msg = "feat(launcher): enforce owner lock liveness checks\n\n# comment mentioning claude\n"
    assert find_violations(strip_git_comments(valid_msg)) == [], "valid commit failed"

    invalid_samples = [
        "fix: bug\n\nCo-authored-by: Claude <noreply@anthropic.com>",
        "chore: docs\n\nGenerated with Claude Code",
        "feat: ui \U0001f916",
        "docs: Assisted-by: Gemini",
    ]
    for sample in invalid_samples:
        assert find_violations(sample), f"expected rejection for: {sample!r}"
    print("check_commit_msg self-test passed")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--file", type=Path, help="Commit message file to validate")
    group.add_argument("--text", help="Arbitrary PR title/body text to validate")
    group.add_argument("--range", help="Git revision range (base..head) to validate")
    group.add_argument("--self-test", action="store_true", help="Run built-in assertions")
    args = parser.parse_args()

    if args.self_test:
        return run_self_test()
    if args.file is not None:
        raw = args.file.read_text(encoding="utf-8")
        return validate_text(strip_git_comments(raw), f"commit message {args.file}")
    if args.text is not None:
        return validate_text(args.text, "pull request text")
    return validate_range(args.range)


if __name__ == "__main__":
    raise SystemExit(main())
