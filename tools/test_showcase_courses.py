"""Verify the showcase CLI with a synthetic Stage directory and no game data."""

import runpy
import struct
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

TOOL = Path(__file__).with_name("gen-showcase-courses.py")
fmt = runpy.run_path(str(TOOL))


def fixture():
    blocks = [b""] * 14
    blocks[0] = bytes(128)
    blocks[1] = bytes(20)
    blocks[6] = struct.pack(">HH16x", 64, 160)
    blocks[7] = (
        b"".join(
            struct.pack(">H9xB4x", kind, setting)
            for kind, setting in [(207, 2), (207, 4), (42, 7), (99, 1)]
        )
        + b"\xff" * 4
    )
    blocks[8] = struct.pack(">6H", 42, 123, 99, 456, 207, 0)
    blocks[9] = struct.pack(">4H16x", 0, 0, 1024, 224)
    course = bytearray(112)
    for i, block in enumerate(blocks):
        struct.pack_into(">II", course, 8 * i, len(course), len(block))
        course.extend(block)
    layer = struct.pack(">10H", 10, 0, 11, 8, 1, 11, 0, 12, 8, 2) + b"\xff\xff"
    return fmt["archive"]({"course1.bin": course, "course1_bgdatL1.bin": layer}).ljust(
        2048, b"\0"
    )


class ShowcaseTests(unittest.TestCase):
    def test_slots_and_resource_headers(self):
        with tempfile.TemporaryDirectory() as tmp:
            stage = Path(tmp)
            template = fixture()
            (stage / "01-01.arc").write_bytes(template)
            out = stage / "out"
            cmd = [sys.executable, TOOL, stage, out, "--cluster", "1", "--ids"]
            bad = subprocess.run([*cmd, "999"], check=False, capture_output=True)
            self.assertEqual(bad.returncode, 2)
            self.assertFalse(out.exists())
            subprocess.run([*cmd, "99,42,99"], check=True, capture_output=True)
            self.assertEqual(len(list(out.glob("*.arc"))), 2)
            for index, (kind, resource) in enumerate([(99, 456), (42, 123)], 1):
                data = (out / f"showcase-{index:03}.arc").read_bytes()
                self.assertEqual(len(data), len(template))
                files = dict(fmt["files"](data))
                blocks = fmt["blocks"](files["course1.bin"])
                self.assertEqual(blocks[8], struct.pack(">4H", kind, resource, 207, 0))
                self.assertEqual(blocks[7][-4:], b"\xff" * 4)
                self.assertEqual(struct.unpack_from(">H", blocks[7], 32)[0], kind)
                self.assertEqual(files["course1_bgdatL1.bin"][-2:], b"\xff\xff")
            self.assertEqual((stage / "01-01.arc").read_bytes(), template)


if __name__ == "__main__":
    unittest.main()
