#!/usr/bin/env python3
"""Read-only repository metrics. Run: python -I tools/progress_audit.py [--diff-tsv PATH]

Counts native adapter entries, Phase 1 name-table coverage, optional diff TSV
pass rate, and Phase 4 game-files source-module coverage. Prints JSON only.
"""

from __future__ import annotations

import argparse
import csv
import json
import re
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]


def tsv_rows(path: Path) -> list[dict[str, str]]:
    with path.open(encoding="utf-8-sig", newline="") as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def adapters() -> int:
    """Unique generated and hand-gated adapter addresses."""
    directory = ROOT / "crates/native-hooks/src"
    files = sorted(directory.glob("generated*.rs")) + [directory / "lib.rs"]
    addresses: set[int] = set()
    fn_re = re.compile(r"\bunsafe\s+fn\s+nx?_([0-9a-fA-F]{8})\b")
    hand_re = re.compile(r"\(\s*(0x[0-9a-fA-F_]+)\s*,\s*[A-Za-z_]")
    for path in files:
        if not path.exists():
            continue
        text = path.read_text(encoding="utf-8")
        addresses.update(int(m.group(1), 16) for m in fn_re.finditer(text))
        if path.name == "lib.rs":
            for start_marker, end_marker in (("const HAND:", "const HAND_GATED:"), ("const HAND_GATED:", "const EXCLUDED:")):
                start = text.find(start_marker)
                end = text.find(end_marker, start)
                if start >= 0 and end > start:
                    block = re.sub(r"//[^\n]*", "", text[start:end])
                    addresses.update(int(m.group(1).replace("_", ""), 16) for m in hand_re.finditer(block))
    return len(addresses)


def diff_metrics(path: Path | None) -> dict[str, object] | None:
    if path is None:
        return None
    rows = tsv_rows(path)
    counts: dict[str, int] = {}
    for row in rows:
        status = row.get("status", "")
        counts[status] = counts.get(status, 0) + 1
    total = len(rows)
    passed = counts.get("pass", 0)
    return {"rows": total, "pass": passed, "pass_rate": (passed / total if total else None), "status_counts": counts}


def phase1_names() -> dict[str, int | float | None]:
    rows = tsv_rows(ROOT / "docs/rust-plan/phase1-name-table.tsv")
    total = len(rows)
    named = sum(bool((row.get("chosenName") or row.get("chosen_name") or "").strip()) for row in rows)
    return {"named": named, "total": total, "coverage": named / total if total else None}


def game_files_coverage() -> dict[str, object]:
    source = ROOT / "crates/game-files/src"
    lib = (source / "lib.rs").read_text(encoding="utf-8")
    exported = set(re.findall(r"^pub\s+mod\s+([a-zA-Z0-9_]+)\s*;", lib, re.MULTILINE))
    present = {p.stem for p in source.glob("*.rs") if p.name != "lib.rs"}
    return {"implemented_modules": len(exported & present), "exported_modules": len(exported), "coverage": len(exported & present) / len(exported) if exported else None}


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--diff-tsv", type=Path, help="diff-test TSV to include in pass-rate metrics")
    args = parser.parse_args()
    diff_path = args.diff_tsv.resolve() if args.diff_tsv else None
    if diff_path is not None and not diff_path.is_file():
        parser.error(f"diff TSV does not exist: {diff_path}")
    print(json.dumps({
        "hooked": {"native_adapter_addresses": adapters()},
        "diff_test": diff_metrics(diff_path),
        "phase1_name_coverage": phase1_names(),
        "phase4_game_files_module_coverage": game_files_coverage(),
    }, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
