#!/usr/bin/env python3
"""Merge clean sequential-recovery bodies over their failure markers.

The one-by-one driver writes `clean/`, `warning/` and `garbage/` buckets.
This script replaces the matching `DECOMPILE_FAILED` file in
`decomp_full` with the recovered body, preserving the inventory filename and
index.  Garbage (`halt_baddata`) is never merged.

Usage:
  scripts/merge_recovered.py \
    --recovered ~/.cache/galaxycraft/decomp_one_by_one \
    --decomp ~/.cache/galaxycraft/decomp_full
"""
from __future__ import annotations

import argparse
import re
from pathlib import Path

HEADER = re.compile(r"^// ([0-9a-fA-F]+) (\S+)")


def address_of(path: Path) -> str | None:
    with path.open(encoding="utf-8", errors="ignore") as f:
        first = f.readline()
    return first.split()[1].lower() if first.startswith("// ") and len(first.split()) > 1 else None


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--recovered", required=True, type=Path)
    parser.add_argument("--decomp", required=True, type=Path)
    parser.add_argument("--include-warning", action="store_true",
                        help="also merge bodies with Ghidra's bad-data warning")
    parser.add_argument("--upgrade-obfuscated", action="store_true",
                        help="also replace existing halt_baddata / bad-instruction bodies when source is clean")
    parser.add_argument("--upgrade-noreturn", action="store_true",
                        help="replace clean bodies when noreturn warnings strictly drop (preserving patched bodies)")
    args = parser.parse_args()

    buckets = [args.recovered / "clean"]
    if args.include_warning:
        buckets.append(args.recovered / "warning")
    merged = 0
    missing = 0
    for bucket in buckets:
        if not bucket.is_dir():
            continue
        for src in sorted(bucket.glob("*.c")):
            addr = address_of(src)
            if not addr:
                continue
            src_text = src.read_text(encoding="utf-8", errors="ignore")
            src_nr = src_text.count("WARNING: Subroutine does not return")
            target = None
            for candidate in args.decomp.glob(f"*_{addr}_*.c"):
                full = candidate.read_text(encoding="utf-8", errors="ignore")
                first = full.splitlines()[0] if full else ""
                replace_failed = "DECOMPILE_FAILED" in first
                replace_obf = (
                    args.upgrade_obfuscated
                    and bucket.name == "clean"
                    and ("halt_baddata" in full or "Control flow encountered bad instruction data" in full)
                )
                replace_nr = (
                    args.upgrade_noreturn
                    and bucket.name == "clean"
                    and ("halt_baddata" not in src_text)
                    and ("Control flow encountered bad instruction data" not in src_text)
                    and ("patches=" not in first or "patches=" in (src_text.splitlines()[0] if src_text else ""))
                    and src_nr < full.count("WARNING: Subroutine does not return")
                )
                if replace_failed or replace_obf or replace_nr:
                    target = candidate
                    break
            if target is None:
                missing += 1
                continue
            target.write_text(src_text, encoding="utf-8")
            merged += 1
    print(f"merged {merged} recovered bodies; {missing} had no failure marker")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
