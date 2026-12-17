"""Minimal Win32 test window rendered inside a disposable hidden desktop."""

from __future__ import annotations

import ctypes
from ctypes import wintypes

import win32_desktop as w32

WS_OVERLAPPEDWINDOW = 0x00CF_0000
WS_VISIBLE = 0x1000_0000
CS_HREDRAW = 0x0002
CS_VREDRAW = 0x0001
WM_PAINT = 0x000F
WM_DESTROY = 0x0002
DT_CENTER = 0x0001
DT_VCENTER = 0x0004
DT_SINGLELINE = 0x0020


class PAINTSTRUCT(ctypes.Structure):
    _fields_ = [
        ("hdc", wintypes.HDC), ("fErase", wintypes.BOOL), ("rcPaint", wintypes.RECT),
        ("fRestore", wintypes.BOOL), ("fIncUpdate", wintypes.BOOL), ("rgbReserved", wintypes.BYTE * 32),
    ]


class WNDCLASSEXW(ctypes.Structure):
    _fields_ = [
        ("cbSize", wintypes.UINT), ("style", wintypes.UINT), ("lpfnWndProc", w32.WNDPROC),
        ("cbClsExtra", ctypes.c_int), ("cbWndExtra", ctypes.c_int),
        ("hInstance", wintypes.HINSTANCE), ("hIcon", wintypes.HICON), ("hCursor", wintypes.HANDLE),
        ("hbrBackground", wintypes.HBRUSH), ("lpszMenuName", wintypes.LPCWSTR),
        ("lpszClassName", wintypes.LPCWSTR), ("hIconSm", wintypes.HICON),
    ]


def run_self_test_window() -> int:
    @w32.WNDPROC
    def wnd_proc(hwnd: int, msg: int, wparam: int, lparam: int) -> int:
        if msg == WM_PAINT:
            ps = PAINTSTRUCT()
            hdc = w32.user32.BeginPaint(hwnd, ctypes.byref(ps))
            top = wintypes.RECT(0, 0, 480, 72)
            body = wintypes.RECT(0, 72, 480, 240)
            b1 = w32.gdi32.CreateSolidBrush(0x006A_3A1E)
            b2 = w32.gdi32.CreateSolidBrush(0x0024_1E1B)
            w32.user32.FillRect(hdc, ctypes.byref(top), b1)
            w32.user32.FillRect(hdc, ctypes.byref(body), b2)
            w32.gdi32.DeleteObject(b1)
            w32.gdi32.DeleteObject(b2)
            w32.gdi32.SetBkMode(hdc, 1)
            w32.gdi32.SetTextColor(hdc, 0x00F4_F4F5)
            w32.user32.DrawTextW(
                hdc, "OwnCode Hidden Desktop OK", -1, ctypes.byref(top),
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            )
            w32.user32.EndPaint(hwnd, ctypes.byref(ps))
            return 0
        if msg == WM_DESTROY:
            w32.user32.PostQuitMessage(0)
            return 0
        return int(w32.user32.DefWindowProcW(hwnd, msg, wparam, lparam))

    hinst = w32.kernel32.GetModuleHandleW(None)
    cls_name = "OwnCodeHiddenSelfTest"
    wc = WNDCLASSEXW(
        cbSize=ctypes.sizeof(WNDCLASSEXW), style=CS_HREDRAW | CS_VREDRAW, lpfnWndProc=wnd_proc,
        hInstance=hinst, lpszClassName=cls_name,
    )
    w32.user32.RegisterClassExW(ctypes.byref(wc))
    hwnd = w32.user32.CreateWindowExW(
        0, cls_name, "OwnCode Hidden SelfTest", WS_OVERLAPPEDWINDOW | WS_VISIBLE,
        40, 40, 480, 240, None, None, hinst, None,
    )
    w32.user32.ShowWindow(hwnd, w32.SW_SHOWNORMAL)
    w32.user32.UpdateWindow(hwnd)
    msg = wintypes.MSG()
    while w32.user32.GetMessageW(ctypes.byref(msg), None, 0, 0) > 0:
        w32.user32.TranslateMessage(ctypes.byref(msg))
        w32.user32.DispatchMessageW(ctypes.byref(msg))
    return 0
