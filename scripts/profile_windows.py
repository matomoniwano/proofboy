"""Read PE sizes and process memory counters for this project's own Lean child."""
import ctypes as c
from ctypes import wintypes as w
from pathlib import Path
import json
import struct
import subprocess

root = Path(__file__).resolve().parents[1]
exe = root / "lean/.lake/build/bin/proofboy.exe"
with exe.open("rb") as f:
    f.seek(0x3c)
    pe = int.from_bytes(f.read(4), "little")
    f.seek(pe + 24)
    header = f.read(112)
    assert header[:2] == b"\x0b\x02", "Expected PE32+ image"
    print("Image bytes:", exe.stat().st_size)
    print("PE code size:", struct.unpack_from("<I", header, 4)[0])
    print("Stack reserve, commit and default heap reserve, commit:",
          struct.unpack_from("<4Q", header, 72))

class Counters(c.Structure):
    _fields_ = [("cb", w.DWORD), ("faults", w.DWORD)] + [
        (key, c.c_size_t) for key in "peakWS ws peakPaged paged peakNonPaged nonPaged private peakPrivate".split()
    ]

query = c.WinDLL("psapi").GetProcessMemoryInfo
query.argtypes = (w.HANDLE, c.POINTER(Counters), w.DWORD)
query.restype = w.BOOL

for case in ("legacy-sol-transfer", "v0-mixed-lookups", "malicious-hidden-instruction"):
    data = next((root / "fixtures").glob(f"*/{case}.json")).read_bytes()
    with subprocess.Popen([exe], stdin=subprocess.PIPE, stdout=subprocess.PIPE) as child:
        out, _ = child.communicate(data, timeout=10)
        assert child.returncode == 0 and json.loads(out)["status"] == "ok"
        counters = Counters()
        counters.cb = c.sizeof(counters)
        if not query(int(child._handle), c.byref(counters), counters.cb):
            raise c.WinError()
        print(f"{case}: peak working set {counters.peakWS}, peak private commit {counters.peakPrivate} bytes")
