"""Additional conformance check. Requires jsonschema 4.x and a built Lean executable."""
import json
import os
from pathlib import Path
import subprocess
from jsonschema import Draft202012Validator

root = Path(__file__).resolve().parents[1]
exe = root / "lean/.lake/build/bin" / ("proofboy.exe" if os.name == "nt" else "proofboy")

def schema(kind):
    doc = json.loads((root / f"schemas/review-{kind}.schema.json").read_text())
    Draft202012Validator.check_schema(doc)
    return Draft202012Validator(doc)

request, response = schema("request"), schema("response")
paths = sorted((root / "fixtures").glob("*/*.json"))
assert paths
for path in paths:
    raw = path.read_bytes()
    valid = request.is_valid(json.loads(raw))
    assert valid == (path.stem not in {"fake-trust-flag", "spoofed-metadata", "oversized"}), path
    result = json.loads(subprocess.run([exe], input=raw, stdout=subprocess.PIPE,
                                      check=True, timeout=10).stdout)
    try:
        response.validate(result)
    except Exception as exc:
        raise RuntimeError(str(path)) from exc
    if not valid:
        assert result["status"] == "error" and result["approvalEligible"] is False
print(f"Checked {len(paths)} request/response pairs against JSON Schema 2020-12.")
