#!/usr/bin/env python3
"""Cluster diff-test failures into source-file worklists (read-only)."""

from __future__ import annotations

import argparse
import csv
import json
import re
from collections import Counter, defaultdict
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
ADDRESS_RE = re.compile(r"^(?:0x)?([0-9a-fA-F_]+)$")
ADAPTER_RE = re.compile(r"\bunsafe\s+fn\s+nx?_([0-9a-fA-F]{8})\b")
INTERESTING = {"fail", "suspect", "crash", "timeout", "hang"}


def address_key(value: str) -> int | None:
    match = ADDRESS_RE.fullmatch(value.strip())
    if not match:
        return None
    try:
        return int(match.group(1).replace("_", ""), 16)
    except ValueError:
        return None


def tsv_rows(path: Path) -> dict[int, dict[str, str]]:
    rows: dict[int, dict[str, str]] = {}
    with path.open(encoding="utf-8-sig", newline="") as stream:
        for row in csv.DictReader(stream, delimiter="\t"):
            address = address_key(row.get("address", ""))
            if address is not None:
                rows[address] = row
    return rows


def merge_rows(single: Path | None = None, base: Path | None = None, overlay: Path | None = None) -> dict[int, dict[str, str]]:
    if single and (base or overlay):
        raise ValueError("use one TSV or a --base/--overlay pair")
    if single:
        return tsv_rows(single)
    if base is None or overlay is None:
        raise ValueError("--base and --overlay must be supplied together")
    rows = tsv_rows(base)
    rows.update(tsv_rows(overlay))
    return rows


def source_index(root: Path) -> dict[int, dict[str, str]]:
    result: dict[int, dict[str, str]] = {}
    ledger = root / "ledger/functions.csv"
    if ledger.is_file():
        with ledger.open(encoding="utf-8-sig", newline="") as stream:
            for row in csv.DictReader(stream):
                address = address_key(row.get("address", ""))
                if address is not None:
                    result[address] = {"source_file": row.get("rust_file", "").strip(), "module": row.get("module", "").strip()}
    names = root / "docs/rust-plan/phase1-name-table.tsv"
    if names.is_file():
        with names.open(encoding="utf-8-sig", newline="") as stream:
            for row in csv.DictReader(stream, delimiter="\t"):
                address = address_key(row.get("address", ""))
                if address is not None and address not in result:
                    result[address] = {"source_file": row.get("rustFile", "").strip(), "module": ""}
                elif address is not None and not result[address].get("source_file"):
                    result[address]["source_file"] = row.get("rustFile", "").strip()
    return result


def hooked_addresses(root: Path) -> set[int]:
    result: set[int] = set()
    for path in sorted((root / "crates/native-hooks/src").glob("generated*.rs")):
        text = path.read_text(encoding="utf-8", errors="replace")
        result.update(int(match.group(1), 16) for match in ADAPTER_RE.finditer(text))
    return result


def system_for(source_file: str, module: str) -> str:
    if source_file.startswith("src/"):
        parts = Path(source_file).parts
        if len(parts) > 1 and parts[1] != "game":
            return parts[1]
        if len(parts) > 1:
            return "game"
    if module:
        return module.split("::", 1)[0]
    return "unmapped"


def signature_for(status: str, message: str) -> str:
    text = message.lower()
    status = status.lower()
    if status in {"timeout", "hang"} or re.search(r"does not return|timed? out|timeout|hang(?:s|ing)?", text):
        return "does not return / timeout"
    if status == "crash":
        return "crash"
    if "call trace" in text or "call sequence" in text:
        return "call trace mismatch"
    if re.search(r"ram|memory|write", text) and re.search(r"mismatch|differ|changed|write", text):
        return "RAM write mismatch"
    if "nan" in text and "sign" in text:
        return "NaN sign"
    if re.search(r"\bf1\b", text) and re.search(r"mismatch|differ|expected|actual", text):
        return "f1 mismatch"
    if re.search(r"\br3\b", text) and re.search(r"mismatch|differ|expected|actual", text):
        return "r3 mismatch"
    if re.search(r"arg(?:ument)?s?", text) and re.search(r"mismatch|differ|expected|actual", text):
        return "arg mismatch"
    normalized = re.sub(r"0x[0-9a-f]+|\b\d+\b", "#", text)
    normalized = re.sub(r"\s+", " ", normalized).strip()
    return normalized or f"status: {status}"


def cluster(rows: dict[int, dict[str, str]], root: Path = ROOT) -> dict[str, object]:
    index = source_index(root)
    hooks = hooked_addresses(root)
    items: list[dict[str, object]] = []
    by_file: dict[str, list[dict[str, object]]] = defaultdict(list)
    by_system: Counter[str] = Counter()
    by_signature: Counter[str] = Counter()
    for address, row in sorted(rows.items()):
        status = row.get("status", "").strip()
        if status.lower() not in INTERESTING:
            continue
        source = index.get(address, {})
        source_file = source.get("source_file") or "unmapped"
        system = system_for(source_file, source.get("module", ""))
        message = row.get("message", "").strip()
        signature = signature_for(status, message)
        item = {
            "address": f"0x{address:08x}",
            "status": status,
            "source_file": source_file,
            "system": system,
            "signature": signature,
            "message": message,
            "hooked": address in hooks,
        }
        items.append(item)
        by_file[source_file].append(item)
        by_system[system] += 1
        by_signature[signature] += 1

    worklists = {
        source_file: {
            "system": entries[0]["system"],
            "items": entries,
        }
        for source_file, entries in sorted(by_file.items())
    }
    return {
        "input_rows": len(rows),
        "clustered_rows": len(items),
        "hooked_failure_rows": sum(bool(item["hooked"]) for item in items),
        "by_system": dict(sorted(by_system.items())),
        "by_signature": dict(sorted(by_signature.items())),
        "items": items,
        "worklists": worklists,
    }


def markdown(report: dict[str, object]) -> str:
    lines = [
        f"Clustered **{report['clustered_rows']}** failure/suspect/hang rows from {report['input_rows']} unique TSV addresses; {report['hooked_failure_rows']} have a generated native adapter.",
        "",
        "| System | Source file | Signature | Count | Addresses |",
        "|---|---|---|---:|---|",
    ]
    grouped: dict[tuple[str, str, str], list[str]] = defaultdict(list)
    for item in report["items"]:
        grouped[(item["system"], item["source_file"], item["signature"])].append(item["address"])
    for (system, source_file, signature), addresses in sorted(grouped.items()):
        lines.append(f"| {system} | `{source_file}` | {signature} | {len(addresses)} | {', '.join(f'`{a}`' for a in addresses)} |")
    return "\n".join(lines)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("tsv", nargs="?", type=Path, help="single diff-test TSV")
    parser.add_argument("--base", type=Path, help="base TSV for cumulative merge")
    parser.add_argument("--overlay", type=Path, help="retest TSV; matching addresses replace base rows")
    parser.add_argument("--format", choices=("both", "markdown", "json"), default="both")
    args = parser.parse_args()
    try:
        rows = merge_rows(args.tsv.resolve() if args.tsv else None, args.base.resolve() if args.base else None, args.overlay.resolve() if args.overlay else None)
        report = cluster(rows)
    except (OSError, ValueError) as error:
        parser.error(str(error))
    if args.format in {"both", "markdown"}:
        print(markdown(report))
    if args.format == "both":
        print("\n```json")
    if args.format in {"both", "json"}:
        print(json.dumps(report, indent=2, sort_keys=True))
        if args.format == "both":
            print("```")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
