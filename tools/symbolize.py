"""Resolve the engine's crash stacktrace frames in our library to Rust source lines.

    python tools/symbolize.py runs/<batch>/gNN/infolog.txt          frames of SkirmishAI.dll found in the infolog
    python tools/symbolize.py --dll <path> 0xf179 0x10be5 ...       given offsets

The engine prints frames of an AI library as offsets into the DLL ("SkirmishAI.dll [0x000000000000f179]"). dbghelp
maps them to function, file and line through the PDB cargo writes beside the DLL (core-rs/target/release), which
matches the installed library as long as nothing was rebuilt since tools/install.ps1. Windows only (dbghelp.dll).
"""
import argparse
import ctypes
import os
import re
import sys
from ctypes import wintypes as W

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DEFAULT_DLL = os.path.join(ROOT, "core-rs", "target", "release", "SkirmishAI.dll")
# the preferred image base the linker gives a 64-bit DLL: offsets are added to it
IMAGE_BASE = 0x180000000


class LINE(ctypes.Structure):
    _fields_ = [("SizeOfStruct", W.DWORD), ("Key", ctypes.c_void_p), ("LineNumber", W.DWORD),
                ("FileName", ctypes.c_char_p), ("Address", ctypes.c_uint64)]


class SYM(ctypes.Structure):
    _fields_ = [("SizeOfStruct", W.ULONG), ("TypeIndex", W.ULONG), ("Reserved", ctypes.c_uint64 * 2),
                ("Index", W.ULONG), ("Size", W.ULONG), ("ModBase", ctypes.c_uint64), ("Flags", W.ULONG),
                ("Value", ctypes.c_uint64), ("Address", ctypes.c_uint64), ("Register", W.ULONG),
                ("Scope", W.ULONG), ("Tag", W.ULONG), ("NameLen", W.ULONG), ("MaxNameLen", W.ULONG),
                ("Name", ctypes.c_char * 1024)]


def resolver(dll):
    dbg = ctypes.WinDLL("dbghelp.dll")
    proc = W.HANDLE(ctypes.windll.kernel32.GetCurrentProcess())
    dbg.SymSetOptions.argtypes = [W.DWORD]
    dbg.SymSetOptions(0x2 | 0x10)  # SYMOPT_UNDNAME | SYMOPT_LOAD_LINES
    dbg.SymInitializeW.argtypes = [W.HANDLE, W.LPCWSTR, W.BOOL]
    dbg.SymInitializeW(proc, os.path.dirname(os.path.abspath(dll)), False)
    dbg.SymLoadModuleExW.restype = ctypes.c_uint64
    dbg.SymLoadModuleExW.argtypes = [W.HANDLE, W.HANDLE, W.LPCWSTR, W.LPCWSTR, ctypes.c_uint64, W.DWORD,
                                     ctypes.c_void_p, W.DWORD]
    base = dbg.SymLoadModuleExW(proc, None, os.path.abspath(dll), None, IMAGE_BASE, 0, None, 0) or IMAGE_BASE
    dbg.SymFromAddr.argtypes = [W.HANDLE, ctypes.c_uint64, ctypes.POINTER(ctypes.c_uint64), ctypes.POINTER(SYM)]
    dbg.SymGetLineFromAddr64.argtypes = [W.HANDLE, ctypes.c_uint64, ctypes.POINTER(W.DWORD), ctypes.POINTER(LINE)]

    def at(off):
        # a frame's address is the return address: the call that was running ends one byte before it
        addr = base + off - 1
        s = SYM()
        s.SizeOfStruct = ctypes.sizeof(SYM) - 1024 + 1
        s.MaxNameLen = 1023
        disp = ctypes.c_uint64()
        name = s.Name.decode(errors="replace") if dbg.SymFromAddr(proc, addr, ctypes.byref(disp), ctypes.byref(s)) else "?"
        ln = LINE()
        ln.SizeOfStruct = ctypes.sizeof(LINE)
        d32 = W.DWORD()
        if dbg.SymGetLineFromAddr64(proc, addr, ctypes.byref(d32), ctypes.byref(ln)):
            return name, f"{ln.FileName.decode(errors='replace')}:{ln.LineNumber}"
        return name, "?"

    return at


def frames_in(infolog):
    pat = re.compile(r"\((\d+)\) .*SkirmishAI\.dll \[0x([0-9a-fA-F]+)\]")
    out = []
    with open(infolog, encoding="utf-8", errors="replace") as f:
        for line in f:
            m = pat.search(line)
            if m and "Anarva" in line:
                out.append((int(m.group(1)), int(m.group(2), 16)))
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("what", nargs="+", help="an infolog, or hex offsets")
    ap.add_argument("--dll", default=DEFAULT_DLL)
    a = ap.parse_args()
    if len(a.what) == 1 and os.path.isfile(a.what[0]):
        frames = frames_in(a.what[0])
        if not frames:
            sys.exit("no Anarva SkirmishAI.dll frames in " + a.what[0])
    else:
        frames = [(i, int(x, 16)) for i, x in enumerate(a.what)]
    at = resolver(a.dll)
    for i, off in frames:
        name, where = at(off)
        print(f"({i}) 0x{off:x} {name} {where}")


if __name__ == "__main__":
    main()
