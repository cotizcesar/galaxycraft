#!/usr/bin/env python3
"""Deobfuscate and recover gameplay-range functions in Ghidra headless."""
from __future__ import annotations

import argparse
import csv
import os
import subprocess
import tempfile
from pathlib import Path

HEADLESS = Path("/opt/ghidra/support/analyzeHeadless")
GHIDRA_SCRIPTS = Path(__file__).resolve().parent / "ghidra"


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--project", type=Path, default=Path.home() / "galaxycraft-work/ghidra_deobf")
    parser.add_argument("--project-name", default="sc32")
    parser.add_argument("--program", default="sc32_runtime_pe.bin")
    parser.add_argument("--ledger", type=Path, default=Path("engine-rust/docs/decomp-ledger.tsv"))
    parser.add_argument("--triage", type=Path, default=Path("engine-rust/docs/triage.tsv"))
    parser.add_argument("--image", type=Path, default=Path.home() / ".cache/galaxycraft/sc32_runtime_pe.bin")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--addresses", nargs="*", help="explicit hex addresses for pilot tests")
    parser.add_argument("--mode", choices=["failed", "failed-prolog", "obfuscated-prolog"], default="failed-prolog")
    parser.add_argument("--min-addr", type=lambda s: int(s, 0), default=0x00560000)
    parser.add_argument("--max-addr", type=lambda s: int(s, 0), default=0x00660000)
    parser.add_argument("--timeout", type=int, default=90)
    parser.add_argument("--max-instructions", type=int, default=1000000)
    parser.add_argument("--max-payload-mb", type=int, default=128)
    args = parser.parse_args()

    args.out.mkdir(parents=True, exist_ok=True)
    rows: list[tuple[str, str]] = []
    if args.addresses:
        for a in args.addresses:
            v = int(a, 16)
            rows.append((f"0x{v:08x}", f"FUN_{v:08x}"))
    else:
        img = args.image.read_bytes()
        def is_prolog(addr_int: int) -> bool:
            off = addr_int - 0x00400000
            if off < 0 or off + 4 > len(img):
                return False
            b = img[off:off+3]
            return b == b"\x55\x8b\xec" or b == b"\x55\x89\xe5"

        if args.mode in ("failed", "failed-prolog"):
            with args.ledger.open(encoding="utf-8") as f:
                for r in csv.DictReader(f, delimiter="\t"):
                    if r["status"] != "decompile_failed":
                        continue
                    v = int(r["address"], 16)
                    if not (args.min_addr <= v <= args.max_addr):
                        continue
                    if args.mode == "failed-prolog" and not is_prolog(v):
                        continue
                    rows.append((f"0x{v:08x}", r["name"]))
        else:
            with args.triage.open(encoding="utf-8") as f:
                for r in csv.DictReader(f, delimiter="\t"):
                    if r["category"] != "obfuscated":
                        continue
                    v = int(r["address"], 16)
                    if not (args.min_addr <= v <= args.max_addr) or not is_prolog(v):
                        continue
                    rows.append((f"0x{v:08x}", f"FUN_{v:08x}"))

    if not rows:
        print("no target rows selected")
        return 0

    list_path = args.out / "targets.tsv"
    with list_path.open("w", encoding="utf-8") as f:
        f.write("address\tname\n")
        for addr_s, name in rows:
            f.write(f"{addr_s}\t{name}\n")

    print(f"running DeobfuscateAndDecompile on {len(rows)} functions -> {args.out}")
    env = os.environ.copy()
    env.setdefault("GHIDRA_HEADLESS_MAXMEM", "6G")
    cmd = [
        str(HEADLESS),
        str(args.project),
        args.project_name,
        "-process", args.program,
        "-noanalysis",
        "-readOnly",
        "-scriptPath", str(GHIDRA_SCRIPTS),
        "-postScript", "DeobfuscateAndDecompile.java",
        str(args.out), str(list_path),
        str(args.timeout), str(args.max_instructions), str(args.max_payload_mb),
    ]
    log_path = args.out / "headless.log"
    with log_path.open("w", encoding="utf-8") as logf:
        proc = subprocess.run(cmd, env=env, stdout=logf, stderr=subprocess.STDOUT)

    print(f"analyzeHeadless exited with {proc.returncode}; log: {log_path}")
    res = args.out / "results.tsv"
    if res.exists():
        print(res.read_text(encoding="utf-8")[:4000])
    return proc.returncode


if __name__ == "__main__":
    raise SystemExit(main())
