"""Minimal pure-stdlib Chrome DevTools Protocol client for WebView2 screenshots and DOM eval."""

from __future__ import annotations

import argparse
import base64
import hashlib
import json
import os
import socket
import struct
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

_WS_MAGIC = "258EAFA5-E914-47DA-95CA-C5AB0C5B11B5"


def wait_for_page_ws(port: int, timeout: float) -> str:
    deadline = time.monotonic() + timeout
    url = f"http://127.0.0.1:{port}/json"
    while time.monotonic() < deadline:
        try:
            with urllib.request.urlopen(url, timeout=1.0) as resp:
                targets = json.loads(resp.read().decode("utf-8"))
            for item in targets:
                if item.get("type") == "page" and item.get("webSocketDebuggerUrl"):
                    return str(item["webSocketDebuggerUrl"])
        except (urllib.error.URLError, TimeoutError, json.JSONDecodeError, OSError):
            pass
        time.sleep(0.15)
    raise TimeoutError(f"no WebView2 CDP page target became ready on port {port}")


def _ws_connect(ws_url: str, timeout: float) -> socket.socket:
    parsed = urllib.parse.urlparse(ws_url)
    host = parsed.hostname or "127.0.0.1"
    port = parsed.port or 80
    path = parsed.path or "/"
    if parsed.query:
        path = f"{path}?{parsed.query}"

    sock = socket.create_connection((host, port), timeout=timeout)
    key = base64.b64encode(os.urandom(16)).decode("ascii")
    req = (
        f"GET {path} HTTP/1.1\r\n"
        f"Host: {host}:{port}\r\n"
        "Upgrade: websocket\r\n"
        "Connection: Upgrade\r\n"
        f"Sec-WebSocket-Key: {key}\r\n"
        "Sec-WebSocket-Version: 13\r\n\r\n"
    )
    sock.sendall(req.encode("ascii"))

    buf = b""
    while b"\r\n\r\n" not in buf:
        chunk = sock.recv(4096)
        if not chunk:
            raise ConnectionError("CDP WebSocket handshake closed prematurely")
        buf += chunk

    header_block = buf.split(b"\r\n\r\n", 1)[0].decode("latin-1")
    expected = base64.b64encode(hashlib.sha1((key + _WS_MAGIC).encode("ascii")).digest()).decode("ascii")
    if "101" not in header_block.splitlines()[0] or expected not in header_block:
        raise ConnectionError(f"invalid CDP WebSocket handshake response: {header_block}")
    return sock


def _ws_send_text(sock: socket.socket, text: str) -> None:
    payload = text.encode("utf-8")
    mask = os.urandom(4)
    length = len(payload)
    header = bytearray([0x81])
    if length < 126:
        header.append(0x80 | length)
    elif length < 65536:
        header.append(0x80 | 126)
        header.extend(struct.pack(">H", length))
    else:
        header.append(0x80 | 127)
        header.extend(struct.pack(">Q", length))
    header.extend(mask)
    masked = bytes(b ^ mask[i % 4] for i, b in enumerate(payload))
    sock.sendall(bytes(header) + masked)


def _recv_exact(sock: socket.socket, n: int) -> bytes:
    buf = bytearray()
    while len(buf) < n:
        chunk = sock.recv(n - len(buf))
        if not chunk:
            raise ConnectionError("unexpected EOF on CDP WebSocket")
        buf.extend(chunk)
    return bytes(buf)


def _ws_recv_text(sock: socket.socket) -> str:
    chunks: list[bytes] = []
    while True:
        b1, b2 = _recv_exact(sock, 2)
        fin = (b1 & 0x80) != 0
        opcode = b1 & 0x0F
        length = b2 & 0x7F
        if length == 126:
            length = struct.unpack(">H", _recv_exact(sock, 2))[0]
        elif length == 127:
            length = struct.unpack(">Q", _recv_exact(sock, 8))[0]
        if (b2 & 0x80) != 0:
            mask = _recv_exact(sock, 4)
            raw = _recv_exact(sock, length)
            payload = bytes(b ^ mask[i % 4] for i, b in enumerate(raw))
        else:
            payload = _recv_exact(sock, length)

        if opcode == 0x8:
            raise ConnectionError("CDP WebSocket closed")
        if opcode == 0x9:
            continue
        chunks.append(payload)
        if fin and opcode in (0x0, 0x1):
            return b"".join(chunks).decode("utf-8")


def _cdp_call(sock: socket.socket, call_id: int, method: str, params: dict[str, object]) -> dict[str, object]:
    _ws_send_text(sock, json.dumps({"id": call_id, "method": method, "params": params}))
    while True:
        msg = json.loads(_ws_recv_text(sock))
        if msg.get("id") == call_id:
            if "error" in msg:
                raise RuntimeError(f"CDP {method} failed: {msg['error']}")
            return dict(msg.get("result", {}))


def capture(
    port: int,
    screenshot_path: Path | None,
    eval_expr: str | None = None,
    timeout: float = 10.0,
) -> dict[str, object]:
    ws_url = wait_for_page_ws(port, timeout)
    sock = _ws_connect(ws_url, timeout)
    try:
        summary: dict[str, object] = {"ws_url": ws_url}
        if screenshot_path is not None:
            res = _cdp_call(sock, 1, "Page.captureScreenshot", {"format": "png"})
            png_bytes = base64.b64decode(str(res["data"]))
            screenshot_path.parent.mkdir(parents=True, exist_ok=True)
            screenshot_path.write_bytes(png_bytes)
            summary["screenshot"] = str(screenshot_path)
            summary["bytes"] = len(png_bytes)
        if eval_expr is not None:
            res = _cdp_call(
                sock,
                2,
                "Runtime.evaluate",
                {"expression": eval_expr, "returnByValue": True, "awaitPromise": True},
            )
            summary["eval"] = res.get("result", {})
        return summary
    finally:
        sock.close()


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--port", type=int, required=True)
    parser.add_argument("--screenshot", type=Path)
    parser.add_argument("--eval", dest="eval_expr")
    parser.add_argument("--timeout", type=float, default=10.0)
    args = parser.parse_args()
    print(json.dumps(capture(args.port, args.screenshot, args.eval_expr, args.timeout)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
