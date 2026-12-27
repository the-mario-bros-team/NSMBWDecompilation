#!/usr/bin/env python3
"""Deterministic read-only coverage report for this checkout.

Usage:
  python -I tools/phase_coverage_report.py
  python -I tools/phase_coverage_report.py --difftest report.tsv --sweep-dirs out/a,out/b

The default output contains a Markdown summary followed by machine-readable
JSON. No files are created or modified.
"""

from __future__ import annotations

import argparse
import csv
import json
import re
from collections import Counter
from pathlib import Path
from typing import Iterable


ROOT = Path(__file__).resolve().parents[1]
PHASE2_TOTAL = 39_233
ADDR_RE = re.compile(r"0x((?:[0-9a-fA-F]{8})|(?:[0-9a-fA-F]{4}_[0-9a-fA-F]{4}))")
GENERATED_FN_RE = re.compile(r"\bunsafe\s+fn\s+nx?_([0-9a-fA-F]{8})\b")
LOG_VALIDATED_RE = re.compile(
    r"^native body\s+0x([0-9a-fA-F]{8}):\s+validated=(\d+)\s+failed=(\d+)\s+inconclusive=(\d+)",
    re.MULTILINE,
)


def read_tsv(path: Path) -> list[dict[str, str]]:
    with path.open("r", encoding="utf-8-sig", newline="") as file:
        return list(csv.DictReader(file, delimiter="\t"))


def read_csv(path: Path) -> list[dict[str, str]]:
    with path.open("r", encoding="utf-8-sig", newline="") as file:
        return list(csv.DictReader(file))


def parse_addresses(text: str) -> set[int]:
    text = re.sub(r"//[^\n]*", "", text)
    return {int(match.group(1).replace("_", ""), 16) for match in ADDR_RE.finditer(text)}


def section(text: str, start: str, end: str) -> str:
    begin = text.find(start)
    if begin < 0:
        return ""
    finish = text.find(end, begin + len(start))
    return text[begin:] if finish < 0 else text[begin:finish]


def hooked_by_system(ledger: list[dict[str, str]]) -> dict[str, int]:
    """Count default registered address entries, grouped by ledger subsystem.

    Generated tabled and extra bodies register by default. Untabled bodies
    register only when present in GATED. Hand bodies always register, while
    hand-gated entries and generated entries omit EXCLUDED addresses.
    """
    hooks = ROOT / "crates/native-hooks/src"
    generated = set()
    untabled = set()
    for path in sorted(hooks.glob("generated*.rs")):
        addresses = {int(m.group(1), 16) for m in GENERATED_FN_RE.finditer(path.read_text(encoding="utf-8"))}
        if path.name == "generated_untabled.rs":
            untabled.update(addresses)
        else:
            generated.update(addresses)

    lib = (hooks / "lib.rs").read_text(encoding="utf-8")
    gated_text = section(lib, "const GATED:", "const HAND_GATED:")
    excluded_text = section(lib, "const EXCLUDED:", "const DIRECT_ORIGINAL:")
    gated = parse_addresses(gated_text)
    excluded = parse_addresses(excluded_text)

    hand = parse_addresses(section(lib, "const HAND:", "const HAND_GATED:"))
    hand_gated = parse_addresses(section(lib, "const HAND_GATED:", "const EXCLUDED:"))
    active = generated | hand | hand_gated | (untabled & gated)
    active -= excluded

    owner: dict[int, str] = {}
    for row in ledger:
        address = row.get("address", "").strip().lower().removeprefix("0x")
        try:
            addr = int(address, 16)
        except ValueError:
            continue
        system = row.get("module", "").split("::", 1)[0].strip() or "unmapped"
        owner.setdefault(addr, system)

    def system(addr: int) -> str:
        known = owner.get(addr)
        if known:
            return known
        for start, end, name in (
            (0x8050_0000, 0x8060_0000, "d_profileNP"),
            (0x8060_0000, 0x80A0_0000, "d_basesNP"),
            (0x80A0_0000, 0x80C0_0000, "d_enemiesNP"),
            (0x80C0_0000, 0x80C8_0000, "d_en_bossNP"),
        ):
            if start <= addr < end:
                return f"{name} (unmapped ledger)"
        return "main.dol (unmapped ledger)"

    counts: Counter[str] = Counter(system(addr) for addr in active)
    return dict(sorted(counts.items()))


def diff_report(path: Path | None) -> dict[str, object] | None:
    if path is None:
        return None
    rows = read_tsv(path)
    counts = Counter(row.get("status", "") for row in rows)
    total = len(rows)
    return {
        "rows": total,
        "status_counts": dict(sorted(counts.items())),
        "pass_rate": counts.get("pass", 0) / total if total else None,
    }


def sweep_report(paths: Iterable[Path]) -> dict[str, object]:
    validated: set[int] = set()
    files = 0
    for root in paths:
        if not root.is_dir():
            raise ValueError(f"sweep directory does not exist: {root}")
        for path in sorted(root.rglob("*.log")):
            files += 1
            text = path.read_text(encoding="utf-8", errors="replace")
            for match in LOG_VALIDATED_RE.finditer(text):
                address, passed, failed, _inconclusive = match.groups()
                if int(passed) > 0 and int(failed) == 0:
                    validated.add(int(address, 16))
    return {"log_files": files, "unique_validated_addresses": len(validated), "denominator": PHASE2_TOTAL, "coverage": len(validated) / PHASE2_TOTAL, "addresses": [f"0x{addr:08x}" for addr in sorted(validated)]}


def build_report(difftest: Path | None, sweep_dirs: list[Path]) -> dict[str, object]:
    ledger = read_csv(ROOT / "ledger/functions.csv")
    ledger_status = Counter(row.get("status", "") for row in ledger)

    name_rows = read_tsv(ROOT / "docs/rust-plan/phase1-name-table.tsv")
    named_rows = sum(bool(row.get("chosenName", "").strip()) for row in name_rows)
    ledger_addresses = {int(row["address"], 16) for row in ledger if row.get("address")}
    name_addresses = {int(row["address"], 16) for row in name_rows if row.get("address")}
    rel_text = (ROOT / "docs/rust-plan/phase1-rel-ownership-audit.md").read_text(encoding="utf-8")
    total_match = re.search(r"\|\s*\*\*Total\*\*\s*\|[^\n]*?\*\*(\d+)\*\*\s*\|", rel_text)
    rel_audit_rows = int(total_match.group(1)) if total_match else None

    game_files = ROOT / "crates/game-files/src"
    exports = set(re.findall(r"^pub\s+mod\s+(\w+)\s*;", (game_files / "lib.rs").read_text(encoding="utf-8"), re.MULTILINE))
    modules = {path.stem for path in game_files.glob("*.rs") if path.name != "lib.rs"}
    game_files_count = len(exports & modules)
    hooked = hooked_by_system(ledger)

    return {
        "phase1": {
            "ledger_functions": len(ledger),
            "ledger_status_counts": dict(sorted(ledger_status.items())),
            "name_table_rows": len(name_rows),
            "name_table_named_rows": named_rows,
            "name_table_name_rate": named_rows / len(name_rows) if name_rows else None,
            "name_table_addresses_in_ledger": len(name_addresses & ledger_addresses),
            "rel_ownership_audit_total": rel_audit_rows,
        },
        "phase2": sweep_report(sweep_dirs) if sweep_dirs else None,
        "phase3": {"default_hooked_count": sum(hooked.values()), "default_hooked_by_system": hooked},
        "diff_test": diff_report(difftest),
        "phase4": {"game_files_modules_present": game_files_count, "game_files_modules_exported": len(exports), "module_coverage": game_files_count / len(exports) if exports else None},
    }


def markdown(report: dict[str, object]) -> str:
    phase1 = report["phase1"]
    phase4 = report["phase4"]
    phase2 = report["phase2"]
    diff = report["diff_test"]
    lines = [
        "| Phase / metric | Result |",
        "|---|---:|",
        f"| Phase 1 ledger translated | {phase1['ledger_status_counts'].get('translated', 0)} / {phase1['ledger_functions']} |",
        f"| Phase 1 chosen names | {phase1['name_table_named_rows']} / {phase1['name_table_rows']} ({phase1['name_table_name_rate']:.2%}) |",
        f"| Phase 1 REL ownership audit | {phase1['rel_ownership_audit_total'] if phase1['rel_ownership_audit_total'] is not None else 'unparsed'} rows |",
        f"| Phase 2 unique validated bodies | {phase2['unique_validated_addresses']} / {phase2['denominator']} |" if phase2 else "| Phase 2 unique validated bodies | pass `--sweep-dirs` to include |",
        f"| Phase 3 default hooked addresses | {report['phase3']['default_hooked_count']} |",
        f"| Phase 4 game-files modules | {phase4['game_files_modules_present']} / {phase4['game_files_modules_exported']} |",
    ]
    if diff:
        rate = diff["pass_rate"]
        lines.append(f"| diff-test pass rate | {diff['status_counts'].get('pass', 0)} / {diff['rows']} ({rate:.2%}) |" if rate is not None else "| diff-test pass rate | no rows |")
    lines.extend(["", "Default hooked addresses by ledger system:", "", "| System | Addresses |", "|---|---:|"])
    lines.extend(f"| {system} | {count} |" for system, count in report["phase3"]["default_hooked_by_system"].items())
    return "\n".join(lines)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--difftest", type=Path, help="optional diff-test TSV report")
    parser.add_argument("--sweep-dirs", default="", help="comma-separated Phase 2 sweep output directories")
    parser.add_argument("--format", choices=("both", "markdown", "json"), default="both")
    args = parser.parse_args()
    difftest = args.difftest.resolve() if args.difftest else None
    if difftest is not None and not difftest.is_file():
        parser.error(f"diff-test TSV does not exist: {difftest}")
    sweep_dirs = [Path(value.strip()).resolve() for value in args.sweep_dirs.split(",") if value.strip()]
    try:
        report = build_report(difftest, sweep_dirs)
    except (OSError, ValueError, KeyError) as error:
        parser.error(str(error))
    if args.format in ("both", "markdown"):
        print(markdown(report))
    if args.format == "both":
        print("\n```json")
    if args.format in ("both", "json"):
        print(json.dumps(report, indent=2, sort_keys=True))
        if args.format == "both":
            print("```")


if __name__ == "__main__":
    main()
