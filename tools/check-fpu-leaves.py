"""Audit the reviewed E1 integer leaves. Usage: check-fpu-leaves.py main.elf ram.bin MAP.txt [prof.txt]

MAP.txt is the address/name map used by analyze-prof.py. The optional F counts
rank the reviewed set only. Inspect Rust implementations manually before adding
addresses: an integer adapter alone says nothing about a body's guest calls.
"""

import argparse
import re
import struct
from itertools import pairwise
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1] / "crates"
SLEEPERS = {
    0x80163280,
    0x80194C50,
    0x801B2F40,
    0x801B5D80,
    0x801DFA50,
    0x802ADDA0,
    0x802BCDE0,
    0x802D6560,
}


def addresses(source, name):
    table = source.split("const " + name + ": &[u32] = &[", 1)[1].split("];", 1)[0]
    return {
        int(a, 16) for a in re.findall(r"0x[\da-fA-F_]+", re.sub("//.*", "", table))
    }


def executable(elf):
    if elf[:6] != b"\x7fELF\x01\x02" or elf[18:20] != b"\x00\x14":
        raise ValueError("expected a big-endian ELF32 PowerPC image")
    offset = struct.unpack_from(">I", elf, 28)[0]
    stride, count = struct.unpack_from(">HH", elf, 42)
    for i in range(count):
        kind, pos, va, _, size, _, flags = struct.unpack_from(
            ">7I", elf, offset + i * stride
        )
        if kind == 1 and flags & 1:
            yield va, elf[pos : pos + size]


def check_code(code):
    # Scan even unreachable words. Only zero alignment after a final blr is padding.
    words = list(struct.unpack(f">{len(code) // 4}I", code))
    while words and words[-1] == 0:
        words.pop()
    if not words or words[-1] != 0x4E800020:
        raise ValueError("missing final blr")
    for i, w in enumerate(words):
        op = w >> 26
        if op in {7, 10, 11, 13, 14, 15, 21, 32, 36, 37, 39, 44}:
            continue
        # lwzx, subf, mulhw, neg, nor, add, sthx, or, srawi. No SPR/MSR or FP.
        if op == 31 and ((w >> 1) & 1023) in {23, 40, 75, 104, 124, 266, 407, 444, 824}:
            continue
        if w in (0x4E800020, 0x4D820020):  # blr, beqlr
            continue
        if op == 16 and w & 3 == 0:  # relative bc without link, within this leaf
            delta = ((w & 0xFFFC) ^ 0x8000) - 0x8000
            if 0 <= i + delta // 4 < len(words):
                continue
        raise ValueError(f"unapproved instruction at +{4 * i:#x}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("elf", "ram", "map"):
        parser.add_argument(name, type=Path)
    parser.add_argument("profile", type=Path, nargs="?")
    args = parser.parse_args()
    segments = list(executable(args.elf.read_bytes()))
    ram = args.ram.read_bytes()
    starts = sorted(
        {
            int(line.split()[0], 16)
            for line in args.map.read_text(
                encoding="utf-8", errors="replace"
            ).splitlines()
            if line.strip()
        }
    )
    ends = dict(pairwise(starts))
    leaves = addresses(
        (ROOT / "hle-os/src/lib.rs").read_text(encoding="utf-8"), "INTEGER_LEAVES"
    )
    hooks = ROOT / "native-hooks/src"
    source = (hooks / "lib.rs").read_text(encoding="utf-8")
    denied = SLEEPERS.copy()
    for name in ("EXCLUDED", "DIRECT_ORIGINAL", "WRONG_RETURN"):
        denied.update(addresses(source, name))
    if not leaves or leaves & denied:
        raise ValueError(f"empty list or denied addresses: {leaves & denied}")
    adapters = "\n".join(
        (hooks / file).read_text(encoding="utf-8")
        for file in ("generated.rs", "generated_untabled.rs")
    )
    counts = {}
    if args.profile:
        for line in args.profile.read_text().splitlines():
            if line.startswith("F "):
                _, pc, count = line.split()
                counts[int(pc, 16)] = int(count)
    for pc in sorted(leaves, key=lambda a: (-counts.get(a, 0), a)):
        end = ends[pc]
        for base, data in segments:
            if base <= pc < end <= base + len(data):
                code = data[pc - base : end - base]
                break
        else:
            raise ValueError(f"{pc:08x}: outside executable ELF segments")
        if code != ram[pc - 0x80000000 : end - 0x80000000]:
            raise ValueError(f"{pc:08x}: RAM mismatch")
        try:
            check_code(code)
        except ValueError as error:
            raise ValueError(f"{pc:08x}: {error}") from error
        addr = f"0x{pc >> 16:04X}_{pc & 65535:04X}"
        if not re.search(rf"\({addr}, n_{pc:08x}, Kind::(Void|Word)\)", adapters):
            raise ValueError(f"{pc:08x}: no integer/void adapter")
        adapter = adapters.split(f"fn n_{pc:08x}(", 1)[1].split("\n}", 1)[0]
        body = adapter.split(") -> u32 {", 1)[1].replace("let _ = (gprs, fprs);", "")
        if re.search(r"\bfprs\b|\bf(32|64)\b|unsafe", body):
            raise ValueError(f"{pc:08x}: review adapter")
        print(f"{pc:08x} OK" + (f"  F={counts.get(pc, 0)}" if args.profile else ""))
    if args.profile:
        print(
            f"Listed skips: {sum(counts.get(a, 0) for a in leaves)} / {sum(counts.values())}"
        )


if __name__ == "__main__":
    main()
