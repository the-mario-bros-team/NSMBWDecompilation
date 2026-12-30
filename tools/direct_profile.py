#!/usr/bin/env python3
"""Rank interpreted instructions in one or more private E1 direct profiles.

python3 -B tools/direct_profile.py --log last-run.log --pcs --limit 20 run.tsv

Use profiles from the same REL layout. Without a log the E1 name table's
runtime addresses are assumed. With a log only the reported modules are used.
Visits count block and single-step starts. Retired counts include every PC in
each completed prefix. Function ends are exclusive and generally inferred
from the next start in the same text section. These are not call counts.
"""

from __future__ import annotations

import argparse
import codecs
import csv
import io
import json
import re
import sys
from bisect import bisect_right
from collections import Counter
from pathlib import Path
from typing import NamedTuple


ROOT = Path(__file__).resolve().parents[1]
HEADER = b"ppc-direct-v1\tE1"
ROW = re.compile(rb"([0-9a-f]{8})\t([0-9]{1,20})((?:\t[0-9a-fA-F]{8}){1,32})(?:\r?\n)?")
MAX_COUNT = (1 << 64) - 1
SWITCH = re.compile(
    r"rust bodies: [1-9][0-9]* REL bodies switched in for module ([1-4]) "
    r"\(text at (0x[0-9a-fA-F]{8})\)"
)
ADAPTER = re.compile(
    r"^/// `(?:untabled )?([^`\r\n]+)` \(`0x([0-9a-f]{8})`\)\.\nunsafe fn nx?_\2\(",
    re.MULTILINE,
)

# E1 section 1 link addresses and sizes from docs/REL2ELF.md. The logged
# address points to text itself, after the module header.
REL_TEXT = {
    1: ("d_profileNP", 0x805000E0, 0x1FB8),
    2: ("d_basesNP", 0x806000F0, 0x1C6004),
    3: ("d_enemiesNP", 0x80A000F0, 0x12A428),
    4: ("d_en_bossNP", 0x80C000F0, 0x5702C),
}
# The .init string table separates the two DOL code ranges (check-fpu-leaves.py).
# The last DOL body is eight bytes (src/engine/main_loop.rs).
DOL_TEXT = ((0x80004000, 0x800046E4), (0x80006780, 0x802ED9D4))


def read_profiles(paths: list[Path]) -> tuple[int, Counter[int], Counter[int]]:
    """Collapse variants by address without retaining any instruction words."""
    rows = retired = 0
    visits, counts = Counter(), Counter()
    for path in paths:
        with path.open("rb") as stream:
            if stream.readline(320) not in (HEADER, HEADER + b"\n", HEADER + b"\r\n"):
                raise ValueError(f"{path}:1: expected ppc-direct-v1 for E1")
            # At most 8 + 1 + 20 + 32 * 9 + CRLF bytes per valid record.
            for number, line in enumerate(iter(lambda: stream.readline(320), b""), 2):
                match = ROW.fullmatch(line)
                if not match:
                    raise ValueError(f"{path}:{number}: invalid PC, count or instruction fields")
                pc = int(match[1], 16)
                hits = int(match[2])
                words = match[3].split()
                if pc % 4 or not hits:
                    raise ValueError(f"{path}:{number}: unaligned PC or zero visits")
                if pc + 4 * (len(words) - 1) > 0xFFFFFFFF:
                    raise ValueError(f"{path}:{number}: PC overflow")
                # Match guest-cpu::blocks::ends_block and ppc-recomp::direct.
                if any(16 <= int(word, 16) >> 26 <= 19 for word in words[:-1]):
                    raise ValueError(f"{path}:{number}: control flow inside block")
                retired += hits * len(words)
                if retired > MAX_COUNT:
                    raise ValueError(f"{path}:{number}: retired instruction count overflow")
                rows += 1
                visits[pc] += hits
                for i in range(len(words)):
                    counts[pc + 4 * i] += hits
    return rows, visits, counts


def log_bases(path: Path) -> dict[int, int]:
    bases = {}
    with path.open("rb") as raw:
        utf16 = raw.peek(2).startswith((codecs.BOM_UTF16_LE, codecs.BOM_UTF16_BE))
        encoding = "utf-16" if utf16 else "utf-8-sig"
        with io.TextIOWrapper(raw, encoding=encoding, errors="replace") as log:
            for number, line in enumerate(log, 1):
                if "REL bodies switched in for module" not in line:
                    continue
                match = SWITCH.fullmatch(line.rstrip("\n"))
                if not match:
                    raise ValueError(f"{path}:{number}: invalid REL record")
                module, base = int(match[1]), int(match[2], 16)
                if bases.setdefault(module, base) != base:
                    raise ValueError(f"{path}:{number}: conflicting REL text bases")
    return bases


class Function(NamedTuple):
    module: str
    start: int
    end: int
    name: str


def functions(root: Path, log: Path | None) -> dict[int, Function]:
    """Index E1 link-time symbols by relocated start, bounded by module text."""
    names = {}
    bases = log_bases(log) if log is not None else {}
    modules = {name: n for n, (name, _, _) in REL_TEXT.items()}
    table = root / "docs/rust-plan/phase1-name-table.tsv"
    with table.open(encoding="utf-8-sig", newline="") as source:
        for row in csv.DictReader(source, delimiter="\t"):
            link = int(row["address"], 16)
            module = modules.get(row["module"])
            if module:
                _, first, size = REL_TEXT[module]
                if not first <= link < first + size:
                    raise ValueError("REL name outside its text section")
                if log is None and row["runtimeAddress"]:
                    base = int(row["runtimeAddress"], 16) - (link - first)
                    if bases.setdefault(module, base) != base:
                        raise ValueError("inconsistent REL name table addresses")
            elif row["module"] != "main" or not any(a <= link < b for a, b in DOL_TEXT):
                continue
            names[link] = row["chosenDisplay"] or row["chosenName"] or row["currentName"]

    # Untabled adapters also supply starts that interrupt otherwise long gaps.
    for path in sorted((root / "crates/native-hooks/src").glob("generated*.rs")):
        for name, address in ADAPTER.findall(path.read_text(encoding="utf-8")):
            names.setdefault(int(address, 16), name)

    sections = [("main", a, b - a, a) for a, b in DOL_TEXT]
    for n, base in bases.items():
        name, link, size = REL_TEXT[n]
        end = base + size
        # Keep REL text in guest RAM and clear of the DOL image and BSS.
        if base % 4 or not (
            0x8042FC3C <= base < end <= 0x81800000 or 0x90000000 <= base < end <= 0x94000000
        ):
            raise ValueError(f"invalid text base for module {n}")
        if any(base < other + length and other < end for _, _, length, other in sections):
            raise ValueError("overlapping text sections")
        sections.append((name, link, size, base))

    index = {}
    for module, link, size, base in sections:
        starts = sorted(a for a in names if link <= a < link + size)
        for start, end in zip(starts, starts[1:] + [link + size]):
            # src/audio/ax.rs documents 632 bytes, then eight bytes of padding.
            if start == 0x801A5C10:
                end = min(end, start + 632)
            pc = base + (start - link)
            index[pc] = Function(module, pc, pc + (end - start), names[start])
    return index


def describe(fn: Function | None, inferred: bool) -> dict:
    if fn is None:
        return dict(module=None, start=None, end=None, name="unknown", attribution="unknown")
    return dict(
        module=fn.module,
        start=f"0x{fn.start:08x}",
        end=f"0x{fn.end:08x}",
        name=fn.name,
        attribution="inferred" if inferred else "start",
    )


def report(paths: list[Path], log: Path | None = None, *, pcs=False, limit=0) -> dict:
    rows, visits, counts = read_profiles(paths)
    index = functions(ROOT, log)
    starts = sorted(index)
    groups = {}
    pc_rows = []
    for pc in sorted(counts, key=lambda a: (-counts[a], a)):
        i = bisect_right(starts, pc) - 1
        fn = index[starts[i]] if i >= 0 else None
        if fn and pc >= fn.end:
            fn = None
        inferred = fn is not None and pc != fn.start
        if fn not in groups:
            groups[fn] = dict(retired=0, visits=0, pcs=0, **describe(fn, inferred))
        group = groups[fn]
        group["retired"] += counts[pc]
        group["visits"] += visits[pc]
        group["pcs"] += 1
        if inferred:
            group["attribution"] = "inferred"
        if pcs and (not limit or len(pc_rows) < limit):
            row = dict(pc=f"0x{pc:08x}", retired=counts[pc], visits=visits[pc])
            pc_rows.append({**row, **describe(fn, inferred)})

    unknown = groups.get(None, {})
    totals = dict(
        rows=rows,
        starts=len(visits),
        visits=sum(visits.values()),
        pcs=len(counts),
        retired=sum(counts.values()),
        functions=len(groups) - int(None in groups),
        unknown_pcs=unknown.get("pcs", 0),
        unknown_visits=unknown.get("visits", 0),
        unknown_retired=unknown.get("retired", 0),
    )
    ranked = sorted(groups.values(), key=lambda g: (-g["retired"], g["start"] is None, g["start"]))
    result = dict(
        version="E1",
        rel_source="log" if log else "table",
        totals=totals,
        functions=ranked[:limit or None],
    )
    if pcs:
        result["pcs"] = pc_rows
    return result


def print_tsv(data: dict) -> None:
    writer = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n")
    summary = [f"# version={data['version']}", f"rel_source={data['rel_source']}"]
    writer.writerow(summary + [f"{key}={value}" for key, value in data["totals"].items()])
    fields = ("retired", "visits", "pcs", "pc", "module", "start", "end", "attribution", "name")
    writer.writerow(["kind", *fields])
    for kind, entries in (("function", data["functions"]), ("pc", data.get("pcs", []))):
        for row in entries:
            writer.writerow([kind, *(row.get(key) for key in fields)])


def main(argv: list[str] | None = None) -> None:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--log", type=Path, help="frontend log for this REL layout")
    parser.add_argument("--pcs", action="store_true", help="also rank instruction addresses")
    parser.add_argument("--format", choices=("json", "tsv"), default="tsv")
    parser.add_argument(
        "--limit", type=int, default=20, help="rows per ranking (default 20, 0 for all)"
    )
    parser.add_argument("profiles", type=Path, nargs="+")
    args = parser.parse_args(argv)
    if args.limit < 0:
        parser.error("--limit must be nonnegative")
    try:
        data = report(args.profiles, args.log, pcs=args.pcs, limit=args.limit)
    except (OSError, ValueError, csv.Error) as exc:
        parser.error(str(exc))
    if args.format == "json":
        print(json.dumps(data, indent=2))
    else:
        print_tsv(data)


if __name__ == "__main__":
    main()
