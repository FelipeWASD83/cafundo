"""The real program, in its real window, on a desktop nobody sees and mute: opens, starts the daily game with Enter, writes
with the dead keys of the keyboard of this computer, refuses, closes and is opened again.

    python tools/window_test.py [program]
"""
import ctypes
import json
import os
import sys
import tempfile
import time
from ctypes import wintypes
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DOWN, UP, CLOSE = 0x100, 0x101, 0x10
PROGRAMS = []
user32 = ctypes.WinDLL("user32", use_last_error=True)


def inside(program, folder, out):
    """Runs on the hidden desktop."""
    import subprocess
    env = {**os.environ, "CAFUNDO_SAVE": folder, "CAFUNDO_DATA": str(ROOT / "data")}
    save = Path(folder) / "progresso.json"

    def window(pid):
        found = []
        kind = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)

        def look(h, _):
            p = wintypes.DWORD()
            user32.GetWindowThreadProcessId(h, ctypes.byref(p))
            title = ctypes.create_unicode_buffer(64)
            user32.GetWindowTextW(h, title, 64)
            if p.value == pid and user32.IsWindowVisible(h):
                if title.value.startswith("Cafund"):
                    found.append(h)
            return True
        user32.EnumWindows(kind(look), 0)
        return found[0] if found else None

    def opened():
        start = time.perf_counter()
        p = subprocess.Popen([program], env=env, stderr=open(Path(folder, "error.txt"), "ab"))
        PROGRAMS.append(p)
        while time.perf_counter() - start < 30:
            h = window(p.pid)
            if h:
                return p, h, time.perf_counter() - start
            time.sleep(0.02)
        raise SystemExit("no window")

    def press(h, vk, scan):
        user32.PostMessageW(h, DOWN, vk, 1 | scan << 16)
        # The letter Windows makes of the key has to come before the key goes up, as with a real keyboard.
        time.sleep(0.04)
        user32.PostMessageW(h, UP, vk, 1 | scan << 16 | 0xC0000000)
        time.sleep(0.03)

    def letter(h, c):
        press(h, ord(c.upper()), user32.MapVirtualKeyW(ord(c.upper()), 0))

    p, h, seconds = opened()
    out["opens in"] = round(seconds, 2)
    box = wintypes.RECT()
    time.sleep(3)
    user32.GetClientRect(h, ctypes.byref(box))
    out["window"] = [box.right, box.bottom]
    layout = user32.GetKeyboardLayout(user32.GetWindowThreadProcessId(h, None))
    out["layout"] = hex(layout & 0xFFFFFFFF)
    # Where the dead keys are in the keyboard of this computer.
    user32.MapVirtualKeyExW.argtypes = [wintypes.UINT, wintypes.UINT, ctypes.c_void_p]
    user32.GetKeyboardLayout.restype = ctypes.c_void_p
    layout = user32.GetKeyboardLayout(user32.GetWindowThreadProcessId(h, None))
    keys = {}
    for scan in range(1, 0x59):
        vk = user32.MapVirtualKeyExW(scan, 3, layout)
        char = user32.MapVirtualKeyExW(vk, 2, layout)
        keys[("dead " if char >> 31 else "") + chr(char & 0xFFFF)] = (vk, scan)
    if "dead \u00b4" in keys:
        acute, tilde, cedilla = keys["dead \u00b4"], keys["dead ~"], keys["\u00c7"]
        typed = ["z", acute, "a", tilde, "o", cedilla, acute, "e", "z", tilde, "a"]
        out["wanted"] = "z\u00e1\u00f5\u00e7\u00e9z\u00e3"
    else:                           # international keyboard, where the cedilla is the accent and the C
        acute, grave = keys["dead '"], keys["dead `"]
        typed = ["z", acute, "a", grave, "a", acute, "c", acute, "e", "z", acute, "o"]
        out["wanted"] = "z\u00e1\u00e0\u00e7\u00e9z\u00f3"
    # A desktop nobody sees never gives the focus: the window is told that it has it.
    user32.PostMessageW(h, 0x86, 1, 0)
    user32.PostMessageW(h, 0x07, 0, 0)
    time.sleep(0.3)
    press(h, 0x0D, 0x1C)            # the daily game
    time.sleep(1.5)
    press(h, 0x0D, 0x1C)            # starts the clock before the three seconds
    time.sleep(0.5)
    for key in typed:
        press(h, *key) if isinstance(key, tuple) else letter(h, key)
    press(h, 0x0D, 0x1C)
    time.sleep(1)
    user32.PostMessageW(h, CLOSE, 0, 0)
    out["closed"] = p.wait(10)
    data = json.loads(save.read_text(encoding="utf-8"))
    current = next(iter(data["daily"].values()), None) or data.get("current")
    out["written"] = [r["text"] for r in current["rounds"][0]["refused"]] if current else None
    out["left"] = current["rounds"][0]["left"] if current else None
    p, h, out["opens again in"] = opened()
    time.sleep(2)
    out["alive"] = p.poll() is None
    user32.PostMessageW(h, CLOSE, 0, 0)
    out["closed again"] = p.wait(10)
    Path(folder, "out.json").write_text(json.dumps(out, ensure_ascii=False), encoding="utf-8")


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    if len(sys.argv) > 3 and sys.argv[1] == "--inside":
        try:
            return inside(sys.argv[2], sys.argv[3], out := {})
        except BaseException as error:
            Path(sys.argv[3], "out.json").write_text(json.dumps({**out, "error": repr(error)}), encoding="utf-8")
            raise
        finally:
            for p in PROGRAMS:
                p.kill()
    from hidden import Desktop
    program = str(Path(sys.argv[1] if len(sys.argv) > 1 else ROOT / "target/release/cafundo.exe").resolve())
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as folder:
        Path(folder, "progresso.json").write_text(json.dumps({"version": 1, "options": {"master": 0.0}}), encoding="utf-8")
        with Desktop() as d:
            d.start(sys.executable, [__file__, "--inside", program, folder])
            d.wait(75)
        out = json.loads(Path(folder, "out.json").read_text(encoding="utf-8"))
        errors = Path(folder, "error.txt").read_text(encoding="utf-8", errors="replace")
    for k, v in out.items():
        print(f"{k}: {v}")
    print(errors)
    good = out.get("written") == [out["wanted"]] and out.get("alive")
    print("ok" if good else "FAILED")
    sys.exit(not good)


if __name__ == "__main__":
    main()
