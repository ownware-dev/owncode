"""Minimal pure-stdlib PNG writer for 24-bit RGB buffers."""

from __future__ import annotations

import struct
import zlib
from pathlib import Path


def _chunk(tag: bytes, payload: bytes) -> bytes:
    crc = zlib.crc32(tag + payload) & 0xFFFF_FFFF
    return struct.pack(">I", len(payload)) + tag + payload + struct.pack(">I", crc)


def write_rgb_png(path: Path, width: int, height: int, rgb_bytes: bytes) -> None:
    if width <= 0 or height <= 0:
        raise ValueError(f"invalid PNG dimensions: {width}x{height}")
    stride = width * 3
    if len(rgb_bytes) != stride * height:
        raise ValueError(f"expected {stride * height} RGB bytes, got {len(rgb_bytes)}")

    raw_rows = bytearray((stride + 1) * height)
    for row in range(height):
        src_start = row * stride
        dst_start = row * (stride + 1)
        raw_rows[dst_start] = 0
        raw_rows[dst_start + 1 : dst_start + 1 + stride] = rgb_bytes[src_start : src_start + stride]

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)
    compressed = zlib.compress(bytes(raw_rows), level=6)
    png = b"\x89PNG\r\n\x1a\n" + _chunk(b"IHDR", ihdr) + _chunk(b"IDAT", compressed) + _chunk(b"IEND", b"")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(png)


def inspect_png_header(path: Path) -> tuple[int, int]:
    data = path.read_bytes()
    if len(data) < 24 or data[:8] != b"\x89PNG\r\n\x1a\n" or data[12:16] != b"IHDR":
        raise ValueError(f"{path} is not a valid PNG")
    width, height = struct.unpack(">II", data[16:24])
    return width, height
