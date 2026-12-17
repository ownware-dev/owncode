"""Win32 ctypes helpers for disposable hidden desktops and PrintWindow capture."""

from __future__ import annotations

import ctypes
from ctypes import wintypes
from pathlib import Path
import time

from png_writer import write_rgb_png

GENERIC_ALL = 0x1000_0000
STARTF_USESHOWWINDOW = 0x0000_0001
BELOW_NORMAL_PRIORITY_CLASS = 0x0000_4000
PW_RENDERFULLCONTENT = 0x0000_0002
DIB_RGB_COLORS = 0
SW_SHOWNORMAL = 1

user32 = ctypes.WinDLL("user32", use_last_error=True)
kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
gdi32 = ctypes.WinDLL("gdi32", use_last_error=True)
WNDPROC = ctypes.WINFUNCTYPE(ctypes.c_ssize_t, wintypes.HWND, wintypes.UINT, wintypes.WPARAM, wintypes.LPARAM)
ENUM_CB = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)


class STARTUPINFOW(ctypes.Structure):
    _fields_ = [
        ("cb", wintypes.DWORD), ("lpReserved", wintypes.LPWSTR), ("lpDesktop", wintypes.LPWSTR),
        ("lpTitle", wintypes.LPWSTR), ("dwX", wintypes.DWORD), ("dwY", wintypes.DWORD),
        ("dwXSize", wintypes.DWORD), ("dwYSize", wintypes.DWORD),
        ("dwXCountChars", wintypes.DWORD), ("dwYCountChars", wintypes.DWORD),
        ("dwFillAttribute", wintypes.DWORD), ("dwFlags", wintypes.DWORD),
        ("wShowWindow", wintypes.WORD), ("cbReserved2", wintypes.WORD),
        ("lpReserved2", ctypes.POINTER(wintypes.BYTE)),
        ("hStdInput", wintypes.HANDLE), ("hStdOutput", wintypes.HANDLE), ("hStdError", wintypes.HANDLE),
    ]


class PROCESS_INFORMATION(ctypes.Structure):
    _fields_ = [
        ("hProcess", wintypes.HANDLE), ("hThread", wintypes.HANDLE),
        ("dwProcessId", wintypes.DWORD), ("dwThreadId", wintypes.DWORD),
    ]


class BITMAPINFOHEADER(ctypes.Structure):
    _fields_ = [
        ("biSize", wintypes.DWORD), ("biWidth", wintypes.LONG), ("biHeight", wintypes.LONG),
        ("biPlanes", wintypes.WORD), ("biBitCount", wintypes.WORD), ("biCompression", wintypes.DWORD),
        ("biSizeImage", wintypes.DWORD), ("biXPelsPerMeter", wintypes.LONG),
        ("biYPelsPerMeter", wintypes.LONG), ("biClrUsed", wintypes.DWORD), ("biClrImportant", wintypes.DWORD),
    ]


user32.DefWindowProcW.argtypes = [wintypes.HWND, wintypes.UINT, wintypes.WPARAM, wintypes.LPARAM]
user32.DefWindowProcW.restype = ctypes.c_ssize_t


def create_hidden_desktop(name: str) -> wintypes.HANDLE:
    hdesk = user32.CreateDesktopW(name, None, None, 0, GENERIC_ALL, None)
    if not hdesk:
        raise ctypes.WinError(ctypes.get_last_error())
    return hdesk


def spawn_on_desktop(cmdline: str, desktop_name: str, env_block: str | None = None) -> tuple[int, int]:
    si = STARTUPINFOW()
    si.cb = ctypes.sizeof(STARTUPINFOW)
    si.lpDesktop = desktop_name
    si.dwFlags = STARTF_USESHOWWINDOW
    si.wShowWindow = SW_SHOWNORMAL
    pi = PROCESS_INFORMATION()
    flags = BELOW_NORMAL_PRIORITY_CLASS | (0x0000_0400 if env_block is not None else 0)
    cmd_buf = ctypes.create_unicode_buffer(cmdline)
    env_ptr = ctypes.create_unicode_buffer(env_block) if env_block is not None else None
    ok = kernel32.CreateProcessW(None, cmd_buf, None, None, False, flags, env_ptr, None, ctypes.byref(si), ctypes.byref(pi))
    if not ok:
        raise ctypes.WinError(ctypes.get_last_error())
    kernel32.CloseHandle(pi.hThread)
    return int(pi.hProcess), int(pi.dwProcessId)


def find_visible_window_for_pid(pid: int, timeout: float) -> int:
    deadline = time.monotonic() + timeout
    found: list[int] = []

    @ENUM_CB
    def callback(hwnd: int, _lparam: int) -> bool:
        win_pid = wintypes.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(win_pid))
        rect = wintypes.RECT()
        if (
            win_pid.value == pid
            and user32.IsWindowVisible(hwnd)
            and user32.GetWindowRect(hwnd, ctypes.byref(rect))
            and (rect.right - rect.left) > 0
            and (rect.bottom - rect.top) > 0
        ):
            found.append(hwnd)
            return False
        return True

    while time.monotonic() < deadline:
        found.clear()
        user32.EnumWindows(callback, 0)
        if found:
            return found[0]
        time.sleep(0.1)
    raise TimeoutError(f"no visible window appeared for PID {pid} within {timeout}s")


def capture_window_png(hwnd: int, out_path: Path) -> tuple[int, int, int]:
    rect = wintypes.RECT()
    if not user32.GetWindowRect(hwnd, ctypes.byref(rect)):
        raise ctypes.WinError(ctypes.get_last_error())
    width, height = max(1, rect.right - rect.left), max(1, rect.bottom - rect.top)
    win_dc = user32.GetWindowDC(hwnd)
    mem_dc = gdi32.CreateCompatibleDC(win_dc)
    bmp = gdi32.CreateCompatibleBitmap(win_dc, width, height)
    old_obj = gdi32.SelectObject(mem_dc, bmp)
    try:
        if not user32.PrintWindow(hwnd, mem_dc, PW_RENDERFULLCONTENT) and not user32.PrintWindow(hwnd, mem_dc, 0):
            raise ctypes.WinError(ctypes.get_last_error())
        bmi = BITMAPINFOHEADER(
            biSize=ctypes.sizeof(BITMAPINFOHEADER), biWidth=width, biHeight=-height,
            biPlanes=1, biBitCount=32, biCompression=0,
        )
        bgra = (ctypes.c_ubyte * (width * height * 4))()
        if gdi32.GetDIBits(mem_dc, bmp, 0, height, bgra, ctypes.byref(bmi), DIB_RGB_COLORS) == 0:
            raise ctypes.WinError(ctypes.get_last_error())
    finally:
        gdi32.SelectObject(mem_dc, old_obj)
        gdi32.DeleteObject(bmp)
        gdi32.DeleteDC(mem_dc)
        user32.ReleaseDC(hwnd, win_dc)

    rgb = bytearray(width * height * 3)
    raw = bytes(bgra)
    rgb[0::3], rgb[1::3], rgb[2::3] = raw[2::4], raw[1::4], raw[0::4]
    distinct = len({(rgb[i], rgb[i + 1], rgb[i + 2]) for i in range(0, min(len(rgb), 15000), 3)})
    write_rgb_png(out_path, width, height, bytes(rgb))
    return width, height, distinct
