#!/usr/bin/env python3
"""Deterministic read-only coverage report for this checkout.

Usage:
  python -I tools/phase_coverage_report.py
  python -I tools/phase_coverage_report.py --difftest report.tsv --sweep-dirs out/a,out/b
  python -I tools/phase_coverage_report.py --validated-list base.txt --validated-list extra.txt

The default output contains a Markdown summary followed by machine-readable
JSON. No files are created or modified.
"""

from __future__ import annotations

import argparse
import codecs
import csv
import io
import json
import re
from collections import Counter
from pathlib import Path
from typing import Iterable


ROOT = Path(__file__).resolve().parents[1]
PHASE2_TOTAL = 39_233
ADDR_RE = re.compile(r"0x((?:[0-9a-fA-F]{8})|(?:[0-9a-fA-F]{4}_[0-9a-fA-F]{4}))")
LOG_VALIDATED_RE = re.compile(
    r"^native body[ \t]+0x([0-9a-fA-F]{8}):[ \t]+validated=(\d+)"
    r"[ \t]+failed=(\d+)[ \t]+inconclusive=(\d+)[ \t]*\r?$",
    re.MULTILINE | re.ASCII,
)


def read_tsv(path: Path) -> list[dict[str, str]]:
    with path.open("r", encoding="utf-8-sig", newline="") as file:
        return list(csv.DictReader(file, delimiter="\t"))


def read_csv(path: Path) -> list[dict[str, str]]:
    with path.open("r", encoding="utf-8-sig", newline="") as file:
        return list(csv.DictReader(file))


def table_addresses(text: str, name: str) -> set[int]:
    """Read one Rust slice. Only the first tuple field is a hook address."""
    match = re.search(rf"\bconst\s+{name}\s*:[^=]+=\s*&\s*\[(.*?)\]\s*;", text, re.DOTALL)
    if not match:
        raise ValueError(f"missing native hook table {name}")
    table = re.sub(r"//[^\n]*", "", match.group(1))
    pattern = ADDR_RE if name in ("GATED", "EXCLUDED") else re.compile(r"\(\s*" + ADDR_RE.pattern)
    return {int(match.group(1), 16) for match in pattern.finditer(table)}


def hooked_by_system(ledger: list[dict[str, str]]) -> dict[str, int]:
    """Count default registered address entries, grouped by ledger subsystem.

    Generated tabled, extra and all REL bodies register by default. Untabled
    DOL bodies require GATED. Hand bodies always register, while
    hand-gated entries and generated entries omit EXCLUDED addresses.
    """
    hooks = ROOT / "crates/native-hooks/src"
    lib = (hooks / "lib.rs").read_text(encoding="utf-8")
    gated = table_addresses(lib, "GATED")
    active = table_addresses(lib, "HAND_GATED")
    for path in sorted(hooks.glob("generated*.rs")):
        text = path.read_text(encoding="utf-8")
        addresses = table_addresses(text, "BODIES")
        if path.name == "generated_untabled.rs":
            addresses &= gated
        active.update(addresses)
        active.update(table_addresses(text, "REL_BODIES"))
    active -= table_addresses(lib, "EXCLUDED")
    active.update(table_addresses(lib, "HAND"))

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


def read_diff_rows(path: Path) -> dict[int, dict[str, str]]:
    merged: dict[int, dict[str, str]] = {}
    for row in read_tsv(path):
        raw = row.get("address", "").strip().lower().removeprefix("0x").replace("_", "")
        try:
            address = int(raw, 16)
        except ValueError:
            continue
        merged[address] = row
    return merged


def diff_report(path: Path | None, base: Path | None = None, overlay: Path | None = None) -> dict[str, object] | None:
    if path is None and base is None and overlay is None:
        return None
    if path is not None and (base is not None or overlay is not None):
        raise ValueError("use --difftest alone or --difftest-base with --difftest-overlay")
    merged: dict[int, dict[str, str]] = {}
    if path is not None:
        merged = read_diff_rows(path)
    else:
        if base is None or overlay is None:
            raise ValueError("--difftest-base and --difftest-overlay must be used together")
        merged.update(read_diff_rows(base))
        merged.update(read_diff_rows(overlay))
    counts = Counter(row.get("status", "") for row in merged.values())
    total = len(merged)
    return {
        "rows": total,
        "source": "merged" if base is not None else "single",
        "overlay_rows": len(read_diff_rows(overlay)) if overlay is not None else None,
        "status_counts": dict(sorted(counts.items())),
        "pass_rate": counts.get("pass", 0) / total if total else None,
    }


def sweep_report(paths: Iterable[Path], validated_lists: Iterable[Path] = ()) -> dict[str, object]:
    validated: set[int] = set()
    for path in validated_lists:
        if not path.is_file():
            raise ValueError(f"validated list does not exist: {path}")
        with path.open(encoding="utf-8-sig") as table:
            for number, line in enumerate(table, 1):
                entry = line.strip()
                if not entry or entry.startswith("#"):
                    continue
                if not re.fullmatch(r"0x[0-9a-fA-F]{8}", entry):
                    raise ValueError(f"{path}:{number}: expected one live address")
                pc = int(entry, 16)
                if not 0x8000_0000 <= pc < 0x8180_0000 or pc % 4:
                    raise ValueError(f"{path}:{number}: expected an aligned MEM1 address")
                validated.add(pc)
    files = 0
    for root in paths:
        if not root.is_dir():
            raise ValueError(f"sweep directory does not exist: {root}")
        for path in sorted(root.rglob("*.log")):
            files += 1
            # Raw frontend output is UTF-8. Also accept BOM-marked PowerShell captures.
            with path.open("rb") as raw:
                utf16 = raw.peek(2).startswith((codecs.BOM_UTF16_LE, codecs.BOM_UTF16_BE))
                encoding = "utf-16" if utf16 else "utf-8-sig"
                with io.TextIOWrapper(raw, encoding=encoding, errors="replace") as log:
                    text = log.read()
            for match in LOG_VALIDATED_RE.finditer(text):
                address, passed, failed, _inconclusive = match.groups()
                if int(passed) > 0 and int(failed) == 0:
                    validated.add(int(address, 16))
    return {"log_files": files, "unique_validated_addresses": len(validated), "denominator": PHASE2_TOTAL, "coverage": len(validated) / PHASE2_TOTAL, "addresses": [f"0x{addr:08x}" for addr in sorted(validated)]}


def optional_name_table(path: Path) -> dict[str, object] | None:
    if not path.is_file():
        return None
    rows = read_tsv(path)
    named = sum(bool((row.get("proven_name", row.get("chosenName")) or "").strip()) for row in rows)
    return {"rows": len(rows), "named_rows": named, "name_rate": named / len(rows) if rows else None}


def partial_closure(path: Path) -> dict[str, object] | None:
    if not path.is_file():
        return None
    text = path.read_text(encoding="utf-8")
    counts = {key: int(value.replace(",", "")) for key, value in re.findall(r"(?im)^\s*[-*]?\s*(?:\*\*)?([\w -]+?)(?:\*\*)?\s*:\s*([\d,]+)\s*$", text)}
    return {"present": True, "reported_counts": counts, "lines": len(text.splitlines())}


def native_runtime_inventory(root: Path) -> dict[str, int] | None:
    if not root.is_dir():
        return None
    files = sorted(root.rglob("*.rs"))
    if not files:
        return {"rust_files": 0, "modules": 0, "test_functions": 0, "test_modules": 0}
    texts = [path.read_text(encoding="utf-8", errors="replace") for path in files]
    return {
        "rust_files": len(files),
        "modules": sum(len(re.findall(r"(?m)^\s*pub(?:\([^)]*\))?\s+mod\s+\w+", text)) for text in texts),
        "test_functions": sum(len(re.findall(r"(?m)^\s*#\[test\]\s*$", text)) for text in texts),
        "test_modules": sum(len(re.findall(r"(?m)^\s*#\[cfg\(test\)\]\s*$", text)) for text in texts),
    }


def build_report(difftest: Path | None, sweep_dirs: list[Path], difftest_base: Path | None = None,
                 difftest_overlay: Path | None = None, validated_lists: Iterable[Path] = ()) -> dict[str, object]:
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

    dol_names_path = ROOT / "docs/rust-plan/phase1-dol-names.tsv"
    closure_path = ROOT / "docs/rust-plan/phase1-partial-closure.md"
    return {
        "phase1": {
            "ledger_functions": len(ledger),
            "ledger_status_counts": dict(sorted(ledger_status.items())),
            "name_table_rows": len(name_rows),
            "name_table_named_rows": named_rows,
            "name_table_name_rate": named_rows / len(name_rows) if name_rows else None,
            "name_table_addresses_in_ledger": len(name_addresses & ledger_addresses),
            "rel_ownership_audit_total": rel_audit_rows,
            "dol_name_table": optional_name_table(dol_names_path),
            "partial_closure": partial_closure(closure_path),
        },
        "phase2": sweep_report(sweep_dirs, validated_lists) if sweep_dirs or validated_lists else None,
        "phase3": {"default_hooked_count": sum(hooked.values()), "default_hooked_by_system": hooked},
        "diff_test": diff_report(difftest, difftest_base, difftest_overlay),
        "phase4": {"game_files_modules_present": game_files_count, "game_files_modules_exported": len(exports), "module_coverage": game_files_count / len(exports) if exports else None, "native_runtime": native_runtime_inventory(ROOT / "crates/native-runtime")},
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
        f"| Phase 1 DOL names | {phase1['dol_name_table']['named_rows']} / {phase1['dol_name_table']['rows']} ({phase1['dol_name_table']['name_rate']:.2%}) |" if phase1["dol_name_table"] else "| Phase 1 DOL names | source table unavailable |",
        f"| Phase 1 REL ownership audit | {phase1['rel_ownership_audit_total'] if phase1['rel_ownership_audit_total'] is not None else 'unparsed'} rows |",
        f"| Phase 1 partial-closure source | {phase1['partial_closure']['lines']} lines |" if phase1["partial_closure"] else "| Phase 1 partial-closure source | source file unavailable |",
        f"| Phase 2 unique validated bodies | {phase2['unique_validated_addresses']} / {phase2['denominator']} ({phase2['coverage']:.2%}) |" if phase2 else "| Phase 2 unique validated bodies | pass `--sweep-dirs` or `--validated-list` to include |",
        f"| Phase 3 default hooked addresses | {report['phase3']['default_hooked_count']} |",
        f"| Phase 4 game-files modules | {phase4['game_files_modules_present']} / {phase4['game_files_modules_exported']} |",
        f"| Phase 4 native-runtime | {phase4['native_runtime']['rust_files']} Rust files; {phase4['native_runtime']['modules']} modules; {phase4['native_runtime']['test_functions']} tests |" if phase4["native_runtime"] else "| Phase 4 native-runtime | source directory unavailable |",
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
    parser.add_argument("--difftest-base", type=Path, help="base diff-test TSV for cumulative merge")
    parser.add_argument("--difftest-overlay", type=Path, help="retest TSV; rows replace matching base addresses")
    parser.add_argument("--sweep-dirs", default="", help="comma-separated Phase 2 sweep output directories")
    parser.add_argument("--validated-list", type=Path, action="append", default=[],
                        help="merge saved Phase 2 live PCs from the same REL bases (repeatable)")
    parser.add_argument("--format", choices=("both", "markdown", "json"), default="both")
    args = parser.parse_args()
    difftest = args.difftest.resolve() if args.difftest else None
    difftest_base = args.difftest_base.resolve() if args.difftest_base else None
    difftest_overlay = args.difftest_overlay.resolve() if args.difftest_overlay else None
    for path in (difftest, difftest_base, difftest_overlay):
        if path is not None and not path.is_file():
            parser.error(f"diff-test TSV does not exist: {path}")
    sweep_dirs = [Path(value.strip()).resolve() for value in args.sweep_dirs.split(",") if value.strip()]
    try:
        report = build_report(difftest, sweep_dirs, difftest_base, difftest_overlay, args.validated_list)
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
