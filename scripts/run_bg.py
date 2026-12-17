"""Run build and test commands gently in the background without starving interactive desktop use."""

from __future__ import annotations

import argparse
import os
import subprocess
import sys

BELOW_NORMAL_PRIORITY_CLASS = 0x00004000


def parse_args(argv: list[str]) -> tuple[int, list[str]]:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--jobs",
        type=int,
        default=4,
        help="Maximum Cargo build jobs (default: 4 to keep CPU headroom)",
    )
    parser.add_argument(
        "command",
        nargs=argparse.REMAINDER,
        help="Command to execute (prefix with --)",
    )
    ns = parser.parse_args(argv)
    cmd = ns.command
    if cmd and cmd[0] == "--":
        cmd = cmd[1:]
    if not cmd:
        parser.error("missing command after --")
    return max(1, ns.jobs), cmd


def main() -> int:
    jobs, cmd = parse_args(sys.argv[1:])
    env = os.environ.copy()
    env.setdefault("CARGO_BUILD_JOBS", str(jobs))

    kwargs: dict[str, object] = {"env": env}
    if os.name == "nt":
        kwargs["creationflags"] = BELOW_NORMAL_PRIORITY_CLASS
    else:
        kwargs["preexec_fn"] = lambda: os.nice(10)

    proc = subprocess.run(cmd, check=False, **kwargs)
    return proc.returncode


if __name__ == "__main__":
    raise SystemExit(main())
