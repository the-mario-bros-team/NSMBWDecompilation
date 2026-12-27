#!/usr/bin/env python3
"""Check README local links, progress bars, and nearby numeric ratios (read-only)."""

from __future__ import annotations

import re
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
BAR_GLYPHS = {"█": 1.0, "▉": 0.875, "▊": 0.75, "▋": 0.625, "▌": 0.5, "▍": 0.375, "▎": 0.25, "▏": 0.125, "░": 0.0}
REF_DEF_RE = re.compile(r"(?m)^\[([^\]]+)\]:\s*<?([^\s>]+)>?")
REF_USE_RE = re.compile(r"!?\[[^\]]*\]\[([^\]]+)\]")
INLINE_LINK_RE = re.compile(r"!?\[[^\]]*\]\((?:<([^>]+)>|([^\s)]+))(?:\s+[^)]*)?\)")
RATIO_RE = re.compile(r"([\d,]+)\s*/\s*([\d,]+)")
PERCENT_RE = re.compile(r"(?:≈\s*)?(\d+(?:\.\d+)?)\s*%")


def validate_readme(text: str, root: Path = ROOT) -> list[str]:
    errors: list[str] = []
    definitions = {key.casefold(): (target, line) for line, (key, target) in enumerate(REF_DEF_RE.findall(text), 1)}
    for key in REF_USE_RE.findall(text):
        if key.casefold() not in definitions:
            errors.append(f"undefined reference link: [{key}]")
    links = [(target, line, "reference") for target, line in definitions.values()]
    for line, row in enumerate(text.splitlines(), 1):
        for match in INLINE_LINK_RE.finditer(row):
            links.append((match.group(1) or match.group(2), line, "inline"))
    for target, line, kind in links:
        if target.startswith(("https://", "http://", "mailto:", "tel:", "data:")):
            continue
        if target.startswith("//"):
            continue
        path_text, _, _anchor = target.partition("#")
        if not path_text:
            continue
        path = (root / path_text).resolve()
        try:
            path.relative_to(root.resolve())
        except ValueError:
            errors.append(f"line {line}: local link escapes repository: {target}")
            continue
        if not path.exists():
            errors.append(f"line {line}: missing local link target: {target}")

    for line, row in enumerate(text.splitlines(), 1):
        if "|" not in row or "`" not in row:
            continue
        match = re.search(r"`([█▉▊▋▌▍▎▏░]+)`\s*(?:\*\*)?(?:≈\s*)?(\d+(?:\.\d+)?)\s*%", row)
        if not match:
            continue
        bar, percent_text = match.groups()
        if len(bar) != 10:
            errors.append(f"line {line}: progress bar has {len(bar)} cells, expected 10")
        value = sum(BAR_GLYPHS[glyph] for glyph in bar) / 10 * 100
        if abs(value - float(percent_text)) > 2.0:
            errors.append(f"line {line}: bar indicates {value:.1f}% but label says {percent_text}%")

        cells = [cell.strip() for cell in row.strip().strip("|").split("|")]
        ratio = RATIO_RE.search(cells[2]) if len(cells) >= 4 else None
        if ratio:
            numerator, denominator = (int(part.replace(",", "")) for part in ratio.groups())
            if denominator and numerator <= denominator:
                expected = numerator / denominator * 100
                if abs(expected - float(percent_text)) > 0.15:
                    errors.append(f"line {line}: {numerator:,}/{denominator:,} is {expected:.2f}% but label says {percent_text}%")
    return errors


def main() -> int:
    errors = validate_readme((ROOT / "README.md").read_text(encoding="utf-8"))
    if errors:
        print("README consistency check failed:")
        for error in errors:
            print(f"- {error}")
        return 1
    print("README local links and progress metrics are consistent.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
