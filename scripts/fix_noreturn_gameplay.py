#!/usr/bin/env python3
"""Clear false NoReturn flags in ghidra_deobf and re-decompile affected gameplay functions."""
from __future__ import annotations

import argparse
import os
import re
import subprocess
from pathlib import Path

HEADLESS = Path("/opt/ghidra/support/analyzeHeadless")
GHIDRA_SCRIPTS = Path(__file__).resolve().parent / "ghidra"
FILE_RE = re.compile(r"^\d+_([0-9a-fA-F]{8})_(.+)\.c$")


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--project", type=Path, default=Path.home() / "galaxycraft-work/ghidra_deobf")
    parser.add_argument("--project-name", default="sc32")
    parser.add_argument("--program", default="sc32_runtime_pe.bin")
    parser.add_argument("--decomp", type=Path, default=Path.home() / ".cache/galaxycraft/decomp_full")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--min-addr", type=lambda s: int(s, 0), default=0x00560000)
    parser.add_argument("--max-addr", type=lambda s: int(s, 0), default=0x00660000)
    parser.add_argument("--timeout", type=int, default=20)
    parser.add_argument("--max-instructions", type=int, default=1000000)
    parser.add_argument("--max-payload-mb", type=int, default=128)
    args = parser.parse_args()

    args.out.mkdir(parents=True, exist_ok=True)
    rows: list[tuple[str, str]] = []
    for p in sorted(args.decomp.glob("*.c")):
        m = FILE_RE.match(p.name)
        if not m:
            continue
        addr = int(m.group(1), 16)
        if not (args.min_addr <= addr <= args.max_addr):
            continue
        text = p.read_text(encoding="utf-8", errors="ignore")
        if "WARNING: Subroutine does not return" in text or "DECOMPILE_FAILED" in text.splitlines()[0]:
            rows.append((f"0x{addr:08x}", m.group(2)))

    list_path = args.out / "targets.tsv"
    with list_path.open("w", encoding="utf-8") as f:
        f.write("address\tname\n")
        for addr_s, name in rows:
            f.write(f"{addr_s}\t{name}\n")

    print(f"running FixFalseNoReturnAndDecompile on {len(rows)} functions -> {args.out}")
    env = os.environ.copy()
    env.setdefault("GHIDRA_HEADLESS_MAXMEM", "6G")
    cmd = [
        str(HEADLESS),
        str(args.project),
        args.project_name,
        "-process", args.program,
        "-noanalysis",
        "-scriptPath", str(GHIDRA_SCRIPTS),
        "-postScript", "FixFalseNoReturnAndDecompile.java",
        str(args.out), str(list_path),
        str(args.timeout), str(args.max_instructions), str(args.max_payload_mb),
    ]
    log_path = args.out / "headless.log"
    with log_path.open("w", encoding="utf-8") as logf:
        proc = subprocess.run(cmd, env=env, stdout=logf, stderr=subprocess.STDOUT)

    print(f"analyzeHeadless exited with {proc.returncode}; log: {log_path}")
    for line in log_path.read_text(encoding="utf-8", errors="ignore").splitlines():
        if "FixFalseNoReturn" in line:
            print(" ", line)
    return proc.returncode


if __name__ == "__main__":
    raise SystemExit(main())
