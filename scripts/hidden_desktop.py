"""Run GUI/window checks inside a disposable hidden Windows desktop without stealing user focus."""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
import tempfile
import uuid
from pathlib import Path

import cdp_capture
from png_writer import inspect_png_header
import win32_desktop as w32


def build_env_block(extra: dict[str, str]) -> str:
    merged = os.environ.copy()
    merged.update(extra)
    items = sorted(merged.items(), key=lambda kv: kv[0].upper())
    return "".join(f"{k}={v}\0" for k, v in items) + "\0"


def run_worker(pid: int, out_png: Path, cdp_port: int | None, cdp_out: Path | None, timeout: float) -> int:
    hwnd = w32.find_visible_window_for_pid(pid, timeout)
    width, height, distinct_colors = w32.capture_window_png(hwnd, out_png)
    payload: dict[str, object] = {
        "hwnd": hwnd,
        "window_png": str(out_png),
        "width": width,
        "height": height,
        "distinct_colors": distinct_colors,
    }
    if cdp_port is not None:
        payload["cdp"] = cdp_capture.capture(cdp_port, cdp_out, timeout=timeout)
    print(json.dumps(payload))
    return 0


def run_on_hidden_desktop(
    target_cmd: list[str],
    out_png: Path,
    cdp_port: int | None = None,
    cdp_out: Path | None = None,
    timeout: float = 15.0,
) -> dict[str, object]:
    if os.name != "nt":
        raise RuntimeError("hidden_desktop.py requires Windows")

    desktop_name = f"OwnCodeTest-{uuid.uuid4().hex[:12]}"
    fg_before = int(w32.user32.GetForegroundWindow())
    hdesk = w32.create_hidden_desktop(desktop_name)
    proc_handle = 0
    try:
        extra_env: dict[str, str] = {}
        temp_udata: tempfile.TemporaryDirectory[str] | None = None
        if cdp_port is not None:
            temp_udata = tempfile.TemporaryDirectory(prefix="owncode-wv2-")
            extra_env["WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS"] = f"--remote-debugging-port={cdp_port}"
            extra_env["WEBVIEW2_USER_DATA_FOLDER"] = temp_udata.name

        env_block = build_env_block(extra_env) if extra_env else None
        proc_handle, pid = w32.spawn_on_desktop(subprocess.list2cmdline(target_cmd), desktop_name, env_block)

        worker_cmd = [
            sys.executable,
            str(Path(__file__).resolve()),
            "--worker",
            "--pid",
            str(pid),
            "--out",
            str(out_png),
            "--timeout",
            str(timeout),
        ]
        if cdp_port is not None:
            worker_cmd.extend(["--cdp-port", str(cdp_port)])
        if cdp_out is not None:
            worker_cmd.extend(["--cdp-out", str(cdp_out)])

        worker_handle, _ = w32.spawn_on_desktop(subprocess.list2cmdline(worker_cmd), desktop_name)
        w32.kernel32.WaitForSingleObject(worker_handle, int(timeout * 1000) + 5000)
        exit_code = w32.wintypes.DWORD(1)
        w32.kernel32.GetExitCodeProcess(worker_handle, w32.ctypes.byref(exit_code))
        w32.kernel32.CloseHandle(worker_handle)
        if exit_code.value != 0:
            raise RuntimeError(f"hidden desktop worker failed with exit code {exit_code.value}")

        fg_after = int(w32.user32.GetForegroundWindow())
        width, height = inspect_png_header(out_png)
        return {
            "desktop": desktop_name,
            "pid": pid,
            "out_png": str(out_png),
            "width": width,
            "height": height,
            "foreground_unchanged": fg_before == fg_after,
        }
    finally:
        if proc_handle:
            w32.kernel32.TerminateProcess(proc_handle, 0)
            w32.kernel32.CloseHandle(proc_handle)
        w32.user32.CloseDesktop(hdesk)


def run_self_test(out_png: Path) -> int:
    cmd = [sys.executable, str(Path(__file__).resolve()), "--self-test-window"]
    result = run_on_hidden_desktop(cmd, out_png, timeout=10.0)
    if not result["foreground_unchanged"]:
        raise RuntimeError(f"foreground window changed during hidden desktop test: {result}")
    if int(result["width"]) < 400 or int(result["height"]) < 200:
        raise RuntimeError(f"unexpected captured dimensions: {result}")
    print(json.dumps(result))
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--worker", action="store_true")
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--self-test-window", action="store_true")
    parser.add_argument("--pid", type=int)
    parser.add_argument("--out", type=Path)
    parser.add_argument("--cdp-port", type=int)
    parser.add_argument("--cdp-out", type=Path)
    parser.add_argument("--timeout", type=float, default=15.0)
    parser.add_argument("command", nargs=argparse.REMAINDER)
    args = parser.parse_args()

    if args.self_test_window:
        import win32_selftest_window

        return win32_selftest_window.run_self_test_window()
    if args.worker:
        if args.pid is None or args.out is None:
            parser.error("--worker requires --pid and --out")
        return run_worker(args.pid, args.out, args.cdp_port, args.cdp_out, args.timeout)
    if args.self_test:
        out_png = args.out or Path("hidden-desktop-selftest.png")
        return run_self_test(out_png)

    cmd = args.command[1:] if args.command and args.command[0] == "--" else args.command
    if not cmd or args.out is None:
        parser.error("usage: hidden_desktop.py --out <png> [--cdp-port N --cdp-out <png>] -- <cmd...>")
    print(json.dumps(run_on_hidden_desktop(cmd, args.out, args.cdp_port, args.cdp_out, args.timeout)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
