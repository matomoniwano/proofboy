"""Compile, replay all Lean guards, and reject unapproved theorem dependencies."""
from pathlib import Path
import re
import subprocess
import sys

root = Path(__file__).resolve().parents[1] / "lean"
subprocess.run(["lake", "build"], cwd=root, check=True)
decls = []
guards = 0
for file in sorted(root.rglob("*.lean")):
    if ".lake" in file.parts:
        continue
    src = file.read_text(encoding="utf-8")
    # This is a source hygiene check. The axiom reports below come from Lean.
    if re.search(r"\b(sorry|admit|sorryAx|axiom|unsafe|partial|native_decide)\b", src):
        sys.exit(f"Disallowed proof or implementation shortcut in {file}")
    guards += len(re.findall(r"(?m)^#guard ", src))
    decls.extend(re.findall(r"(?m)^(?:theorem|lemma) ([\w'.]+)", src))

if not decls or len(decls) != len(set(decls)):
    sys.exit("Missing or duplicate theorem names")
program = "import ProofBoy\n" + "".join(f"#print axioms ProofBoy.{d}\n" for d in decls)
proc = subprocess.run(["lake", "env", "lean", "--stdin"], cwd=root, input=program,
                      stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                      encoding="utf-8", errors="replace")
print(proc.stdout)
proc.check_returncode()
allowed = {"propext", "Classical.choice", "Quot.sound"}
for name in decls:
    found = re.search(r"'ProofBoy\." + re.escape(name) +
                      r"' (?:does not depend on any axioms|depends on axioms:\s*\[([^\]]*)\])",
                      proc.stdout)
    if not found:
        sys.exit("Missing dependency report for " + name)
    unexpected = {s.strip() for s in (found[1] or "").split(",") if s.strip()} - allowed
    if unexpected:
        sys.exit(f"Unapproved axiom for {name}: {unexpected}")
print(f"Audited {len(decls)} theorems. Build includes {guards} Lean #guard checks.")
