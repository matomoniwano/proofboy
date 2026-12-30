"""Copy the local simulator and its interpreter to an adjacent portable folder."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess

root = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser()
parser.add_argument("output", type=Path, help="new directory for the portable demo")
dest = parser.parse_args().output.resolve()
if os.name != "nt":
    raise SystemExit("Build the Windows demo on Windows.")
dest.mkdir(parents=True, exist_ok=False)

def command(*args):
    return subprocess.check_output(args, cwd=root, text=True, encoding="utf-8").strip()

meta = json.loads(command("cargo", "metadata", "--locked", "--format-version", "1",
                          "--filter-platform", "x86_64-pc-windows-msvc"))
shutil.copy2(Path(meta["target_directory"]) / "debug/proofboy-simulator.exe", dest)
shutil.copy2(root / "lean/.lake/build/bin/proofboy.exe", dest)
shutil.copytree(root / "fixtures", dest / "fixtures")

# Preserve notices from the linked runtimes and the simulator dependency tree.
notices = dest / "notices"
notices.mkdir()
lean = Path(subprocess.check_output(["lean", "--print-prefix"], cwd=root / "lean",
                                    text=True, encoding="utf-8").strip())
rust = Path(command("rustc", "--print", "sysroot")) / "share/doc/rust"
for directory, tag in ((lean, "lean"), (rust, "rust")):
    for item in directory.glob("LICENSE*"):
        if item.is_file():
            shutil.copy2(item, notices / f"{tag}-{item.name}.txt")
if (rust / "licenses").is_dir():
    shutil.copytree(rust / "licenses", notices / "rust")
if (rust / "COPYRIGHT-library.html").is_file():
    shutil.copy2(rust / "COPYRIGHT-library.html", notices)
packages = {p["id"]: p for p in meta["packages"]}
edges = {n["id"]: n["dependencies"] for n in meta["resolve"]["nodes"]}
stack = [k for k, v in packages.items() if v["name"] == "proofboy-simulator"]
seen = set()
licenses = []
while stack:
    k = stack.pop()
    if k in seen:
        continue
    seen.add(k)
    stack.extend(edges[k])
    p = packages[k]
    if not p["source"]:
        continue
    name = f"{p['name']}-{p['version']}"
    licenses.append(f"{name}  {p['license']}  https://crates.io/crates/{p['name']}/{p['version']}")
    directory = Path(p["manifest_path"]).parent
    for item in directory.iterdir():
        if item.is_file() and item.name.upper().startswith(("LICENSE", "COPYING", "NOTICE")):
            shutil.copy2(item, notices / f"{name}-{item.name}.txt")
(notices / "crates.txt").write_text("\n".join(sorted(licenses)) + "\n", encoding="utf-8")
(dest / "proofboy-demo.txt").write_text("""ProofBoy  /  Offline simulator  /  Windows x64

Open proofboy-simulator.exe in a terminal at least 44 columns by 23 rows.
Keep proofboy.exe, this marker and fixtures/ together with the simulator.
The bundle is unsigned. Only use a trusted local copy.

Press Enter at boot. Pick Wallet review with Z and choose a fixture with arrows.
Z opens and advances. Left goes back. X rejects. Escape cancels or exits.
On the last eligible page, press Enter to arm and Z to confirm the simulation.
Z then shows the original message. X returns home.
A blocked review stays blocked on every page.

Try these examples in PowerShell.
.\\proofboy-simulator.exe --fixture legacy-sol-transfer
.\\proofboy-simulator.exe --fixture v0-multiple-lookups
.\\proofboy-simulator.exe --fixture malicious-hidden-instruction

Add --dump to print review pages without confirming.
No private keys, actual signatures, chain authentication or broadcasts.
""", encoding="utf-8")
