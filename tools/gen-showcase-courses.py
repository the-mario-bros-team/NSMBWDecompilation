#!/usr/bin/env python3
"""Build local, single-zone actor test fixtures from an extracted Stage directory.

    python tools/gen-showcase-courses.py GAME/files/Stage OUT --ids 20,57,147

Omit --ids for every kind with a retail placement. Use --ids-file for a
comma/whitespace list of uncovered *sprite IDs*, not PPC addresses. Mount one
output as Stage/01-01.arc in a disposable game copy. Use --cluster 1 to
isolate crashes. A resource record does not supply a boss script, parent,
path or event, so placement alone is never evidence of live coverage.
"""

import argparse
import re
import struct
from pathlib import Path

MAGIC = 0x55AA382D
NODE = struct.Struct(">III")
BLOCK = struct.Struct(">II")
TILE = struct.Struct(">5H")
END = b"\xff" * 4
QUESTION = 207


def files(data):
    """Read U8 nodes without extracting any paths to disk (tools/u8.mjs)."""
    magic, root, size, start = struct.unpack_from(">4I", data)
    if magic != MAGIC or not 32 <= root < root + size <= start <= len(data):
        raise ValueError("invalid U8 header")
    count = NODE.unpack_from(data, root)[2]
    strings = root + count * NODE.size
    if not count or strings >= root + size:
        raise ValueError("bad U8 node count")
    for i in range(1, count):
        name, offset, length = NODE.unpack_from(data, root + i * NODE.size)
        if name >> 24 == 1:
            continue
        if name >> 24 or offset < start or offset + length > len(data):
            raise ValueError("bad U8 file range")
        at = strings + name
        end = data.index(0, at, root + size)
        yield data[at:end].decode("ascii"), data[offset : offset + length]


def archive(entries):
    count = 2 + len(entries)
    names = bytearray(b"\0course\0")
    offsets = []
    for name in entries:
        offsets.append(len(names))
        names.extend(name.encode("ascii") + b"\0")
    size = count * NODE.size + len(names)
    start = (32 + size + 31) & ~31
    out = bytearray(start)
    struct.pack_into(">4I", out, 0, MAGIC, 32, size, start)
    NODE.pack_into(out, 32, 1 << 24, 0, count)
    NODE.pack_into(out, 44, (1 << 24) | 1, 0, count)
    out[32 + count * NODE.size : 32 + size] = names
    for i, (name, data) in enumerate(zip(offsets, entries.values()), 2):
        NODE.pack_into(out, 32 + i * NODE.size, name, len(out), len(data))
        out.extend(data)
        out.extend(bytes(-len(out) % 32))
    return out


def blocks(data):
    # crates/game-files/src/course.rs, zero-based block indices.
    if len(data) < 112:
        raise ValueError("short course header")
    result = []
    for at, size in BLOCK.iter_unpack(data[:112]):
        if (size and at < 112) or at + size > len(data):
            raise ValueError("bad course block range")
        result.append(data[at : at + size])
    return result


def catalog(stage):
    donors = {}
    items = {}
    for path in sorted(stage.glob("*.arc")):
        try:
            for name, data in files(path.read_bytes()):
                if not re.fullmatch(r"course[1-4]\.bin", name):
                    continue
                b = blocks(data)
                resources = dict(struct.iter_unpack(">H2s", b[8]))
                if not b[7].endswith(END):
                    raise ValueError("missing sprite terminator")
                for kind, settings, tail in struct.iter_unpack(">H4x6sx3s", b[7][:-4]):
                    if kind not in resources:
                        continue
                    # Prefer ungated placements. Keep settings, layer and the
                    # matching resource bytes together from the same donor.
                    row = (settings, tail, resources[kind])
                    donors[kind] = min(row, donors.get(kind, row))
                    if kind == QUESTION and settings[:5] == bytes(5):
                        items.setdefault(settings[5], row)
        except (ValueError, struct.error) as exc:
            raise ValueError(f"{path.name}: {exc}") from exc
    if not {2, 4} <= items.keys():
        raise ValueError(
            "missing retail power-up blocks (supply the full Stage directory)"
        )
    return donors, [items[2], items[4]]


def room(base, kinds, donors, items):
    b = blocks(base["course1.bin"])
    # Keep 1-1's tilesets, camera, backgrounds and normal start entrance.
    entrance = next(e for (e,) in struct.iter_unpack("20s", b[6]) if e[8] == b[1][16])
    x, y = struct.unpack_from(">HH", entrance)
    left, top, width, height = struct.unpack_from(">4H", b[9])
    floor = y + 16
    if (
        len(b[9]) != 24
        or entrance[13] != b[9][12]
        or left % 16
        or floor % 16
        or not left <= x < x + 192 + len(kinds) * 48 <= left + width
        or not top <= floor - 64 < floor < top + height
    ):
        raise ValueError("unsupported 01-01 start zone")
    b[6] = entrance
    sprites = bytearray()
    used = {}

    def place(kind, row, px, py):
        settings, tail, resource = row
        sprites.extend(
            struct.pack(">HHH6sB3s", kind, px, py, settings, entrance[13], tail)
        )
        used[kind] = resource

    for i, item in enumerate(items):
        place(QUESTION, item, x + 32 + 48 * i, floor - 64)
    for i, kind in enumerate(kinds):
        place(kind, donors[kind], x + 144 + 48 * i, floor - 16)
    b[7] = sprites + END
    b[8] = b"".join(struct.pack(">H2s", k, used[k]) for k in sorted(used))
    b[10:] = [b""] * 4  # no old triggers, scroll records or paths
    course = bytearray(112)
    for i, block in enumerate(b):
        BLOCK.pack_into(course, i * BLOCK.size, len(course), len(block))
        course.extend(block)

    # Stretch the actual surface and fill under the entry across the zone.
    tiles = list(TILE.iter_unpack(base["course1_bgdatL1.bin"][:-2]))
    layer = bytearray()
    for ty in (floor // 16, floor // 16 + 1):
        tile, _, _, _, h = next(
            t for t in tiles if t[2] == ty and t[1] <= x // 16 < t[1] + t[3]
        )
        layer.extend(TILE.pack(tile, left // 16, ty, (width + 15) // 16, h))
    return archive({"course1.bin": course, "course1_bgdatL1.bin": layer + b"\xff\xff"})


def main():
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("stage", type=Path)
    parser.add_argument("output", type=Path, help="new directory outside the checkout")
    group = parser.add_mutually_exclusive_group()
    group.add_argument("--ids")
    group.add_argument("--ids-file", type=Path)
    parser.add_argument(
        "--cluster", type=int, default=12, help="1 to 24 target kinds per room"
    )
    args = parser.parse_args()
    if not 1 <= args.cluster <= 24:
        parser.error("--cluster must be 1 to 24")
    if Path(__file__).resolve().parents[1] in args.output.resolve().parents:
        parser.error("keep generated game data outside the checkout")
    try:
        template = (args.stage / "01-01.arc").read_bytes()
        base = dict(files(template))
        donors, items = catalog(args.stage)
        ids = (
            args.ids_file.read_text(encoding="utf-8-sig") if args.ids_file else args.ids
        )
        kinds = (
            sorted(donors)
            if ids is None
            else list(dict.fromkeys(int(s) for s in ids.replace(",", " ").split()))
        )
        missing = sorted(set(kinds) - donors.keys())
        if not kinds or missing:
            parser.error(f"expected retail sprite IDs, missing donors for {missing}")
        args.output.mkdir(parents=True, exist_ok=False)
        for start in range(0, len(kinds), args.cluster):
            batch = kinds[start : start + args.cluster]
            path = args.output / f"showcase-{start // args.cluster + 1:03}.arc"
            # The extracted disc and existing map states use the original
            # FST length for DVD reads. A shorter host file gives a short read.
            data = room(base, batch, donors, items)
            if len(data) > len(template):
                parser.error("room exceeds the 01-01.arc slot, reduce --cluster")
            path.write_bytes(data.ljust(len(template), b"\0"))
            print(path.name, *batch)
    except (OSError, ValueError, struct.error, KeyError, StopIteration) as exc:
        parser.error(
            f"cannot build showcase from Stage: {exc or 'missing entrance or floor'}"
        )


if __name__ == "__main__":
    main()
