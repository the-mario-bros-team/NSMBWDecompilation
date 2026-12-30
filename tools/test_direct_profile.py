"""Direct profile regressions with synthetic profiles and logs in memory."""

import csv
import io
import json
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path
from unittest.mock import patch

if __package__:
    from . import direct_profile as tool
else:
    import direct_profile as tool


HEADER = b"ppc-direct-v1\tE1\n"
FIRST, SECOND, LOG = Path("first.tsv"), Path("second.tsv"), Path("run.log")


def switched(module, base):
    return f"rust bodies: 7 REL bodies switched in for module {module} (text at {base:#010x})\n"


class DirectProfileTests(unittest.TestCase):
    def setUp(self):
        self.files = {}
        real_open = Path.open

        def open_input(path, *args, **kwargs):
            if path in self.files:
                return io.BufferedReader(io.BytesIO(self.files[path]))
            return real_open(path, *args, **kwargs)

        inputs = patch.object(Path, "open", open_input)
        inputs.start()
        self.addCleanup(inputs.stop)

    def test_merge_variants_steps_and_overlaps_across_a_function_boundary(self):
        self.files[FIRST] = (
            HEADER
            + b"80004028\t3\t11111111\t22222222\t33333333\n"
            + b"80004028\t2\t11111111\t22222222\taaaaaaaa\n"
            + b"80004028\t5\t11111111\n"
            + b"8000402c\t7\t22222222\t33333333\n"
        )
        self.files[SECOND] = (
            b"ppc-direct-v1\tE1\r\n"
            b"80004028\t11\t11111111\t22222222\t33333333\r\n"
            b"80004030\t13\t33333333"
        )
        data = tool.report([FIRST, SECOND], pcs=True)
        self.assertEqual(data, tool.report([SECOND, FIRST], pcs=True))
        self.assertEqual(
            data["totals"],
            dict(
                rows=6, starts=3, visits=41, pcs=3, retired=80, functions=2,
                unknown_pcs=0, unknown_visits=0, unknown_retired=0,
            ),
        )
        self.assertEqual(
            [(r["pc"], r["retired"], r["visits"]) for r in data["pcs"]],
            [("0x80004030", 36, 13), ("0x8000402c", 23, 7), ("0x80004028", 21, 21)],
        )
        self.assertEqual(
            [(r["start"], r["retired"], r["visits"], r["attribution"]) for r in data["functions"]],
            [("0x80004000", 44, 28, "inferred"), ("0x80004030", 36, 13, "start")],
        )

    def test_no_fallback_header_and_maximum_valid_rows(self):
        self.files[FIRST] = HEADER
        empty = tool.report([FIRST], pcs=True)
        self.assertEqual(empty["functions"], [])
        self.assertEqual(empty["pcs"], [])
        self.assertFalse(any(empty["totals"].values()))
        self.files[FIRST] = HEADER + b"ffffff80\t1" + b"\t00000000" * 31 + b"\t40000000\r\n"
        _, _, counts = tool.read_profiles([FIRST])
        self.assertEqual(len(counts), 32)
        self.assertEqual(counts[0xFFFFFFFC], 1)
        self.files[FIRST] = HEADER + b"fffffffc\t18446744073709551615\tffffffff\n"
        self.assertEqual(tool.read_profiles([FIRST])[2][0xFFFFFFFC], 2**64 - 1)
        with self.assertRaisesRegex(ValueError, "overflow"):
            tool.read_profiles([FIRST, FIRST])

    def test_malformed_profiles_never_echo_fields(self):
        for row in (
            b"8000400\t1\tdeadbeef", b"8000400C\t1\tdeadbeef", b"80004002\t1\tdeadbeef",
            b"80004000\t0\tdeadbeef", b"80004000\t-1\tdeadbeef", b"80004000\t+1\tdeadbeef",
            b"80004000\t18446744073709551616\tdeadbeef",
            b"80004000\t9223372036854775808\tdeadbeef\tdeadbeef",
            b"fffffffc\t1\tdeadbeef\tdeadbeef",
            b"80004000\t1", b"80004000\t1\tdeadbeef\t", b"80004000\t1\tdeadbee",
            b"80004000\t1\t+eadbeef", b"80004000\t1\tdeadbeeg", b"80004000\t1\t\xff",
            b"80004000\t1" + b"\tdeadbeef" * 33, b"80004000\t1\t4fffffff\tdeadbeef", b"",
        ):
            with self.subTest(row=row):
                self.files[FIRST] = HEADER + row + b"\n"
                with self.assertRaisesRegex(ValueError, "first.tsv:2") as error:
                    tool.read_profiles([FIRST])
                self.assertNotIn("deadbeef", str(error.exception))

    def test_empty_wrong_or_incompatible_header(self):
        self.files[FIRST] = HEADER
        for header in (b"", b"ppc-direct-v2\tE1", b"ppc-direct-v1\tP1", HEADER.rstrip() + b" "):
            with self.subTest(header=header):
                self.files[SECOND] = header
                with self.assertRaisesRegex(ValueError, "second.tsv:1"):
                    tool.read_profiles([FIRST, SECOND])

    def test_relocated_text_is_bounded_and_generated_starts_split_ranges(self):
        bases = {1: 0x81000000, 2: 0x81400000, 3: 0x81100000, 4: 0x81300000}
        log = "noise\n" + "".join(switched(n, a) for n, a in bases.items()) + switched(1, bases[1])
        self.files[LOG] = log.encode("utf-16")
        addresses = [*bases.values(), 0x81400194, 0x81001FB4, 0x81001FB8, 0x806000F0, 0x800067B0]
        self.files[FIRST] = HEADER + b"".join(
            f"{a:08x}\t2\t11111111\n".encode() for a in addresses
        )
        data = tool.report([FIRST], LOG, pcs=True)
        pcs = {int(r["pc"], 16): r for r in data["pcs"]}
        for n, name in enumerate(("d_profileNP", "d_basesNP", "d_enemiesNP", "d_en_bossNP"), 1):
            self.assertEqual(pcs[bases[n]]["module"], name)
            self.assertEqual(pcs[bases[n]]["start"], pcs[bases[n]]["pc"])
        self.assertEqual(pcs[0x81400194]["start"], "0x81400190")
        self.assertEqual(pcs[0x81400194]["attribution"], "inferred")
        self.assertEqual(pcs[0x800067B0]["start"], "0x800067b0")
        self.assertEqual(pcs[0x81001FB4]["module"], "d_profileNP")
        for pc in (0x81001FB8, 0x806000F0):
            self.assertEqual(pcs[pc]["attribution"], "unknown")
        self.assertEqual(data["totals"]["unknown_retired"], 4)

    def test_missing_module_and_padding_stay_unknown(self):
        self.files[LOG] = switched(1, 0x81000000).encode()
        self.files[FIRST] = HEADER + (
            b"8076d770\t2\t00000000\n800046e4\t3\t00000000\n"
            b"801a5e84\t5\t00000000\t00000000\n802ed9e0\t7\t00000000\n"
        )
        self.assertEqual(tool.report([FIRST])["totals"]["unknown_retired"], 15)
        unknown, callback = tool.report([FIRST], LOG)["functions"]
        self.assertEqual((unknown["attribution"], unknown["retired"]), ("unknown", 17))
        self.assertEqual((callback["name"], callback["retired"]), ("AXFXDelayExpCallback", 5))
        self.assertEqual((callback["start"], callback["end"]), ("0x801a5c10", "0x801a5e88"))

    def test_conflicting_overlapping_and_invalid_modules(self):
        for log in (
            switched(1, 0x81000000) + switched(1, 0x81100000),
            switched(1, 0x81000000) + switched(3, 0x81000004),
            switched(1, 0x81000001), switched(2, 0xFFFFFFFC), switched(3, 0x80004000),
            switched(5, 0x81000000),
        ):
            with self.subTest(log=log):
                self.files[LOG] = log.encode()
                with self.assertRaises(ValueError):
                    tool.functions(tool.ROOT, LOG)

    def test_cli_limits_ties_and_no_word_output(self):
        self.files[FIRST] = HEADER + (
            b"90000000\t1\tdeadbeef\n80004030\t3\tdeadbeef\n80004000\t3\tdeadbeef\n"
        )
        output = io.StringIO()
        with redirect_stdout(output):
            tool.main(["--pcs", "--format", "json", "--limit", "1", str(FIRST)])
        self.assertNotIn("deadbeef", output.getvalue())
        data = json.loads(output.getvalue())
        self.assertEqual([r["pc"] for r in data["pcs"]], ["0x80004000"])
        self.assertEqual([r["start"] for r in data["functions"]], ["0x80004000"])
        self.assertEqual(data["totals"]["unknown_pcs"], 1)
        self.assertEqual(data["totals"]["retired"], 7)
        output = io.StringIO()
        with redirect_stdout(output):
            tool.main(["--limit", "0", str(FIRST)])
        self.assertNotIn("deadbeef", output.getvalue())
        summary, *lines = output.getvalue().splitlines()
        self.assertIn("retired=7", summary)
        records = list(csv.DictReader(lines, delimiter="\t"))
        self.assertEqual([r["retired"] for r in records], ["3", "3", "1"])
        self.assertEqual([r["kind"] for r in records], ["function"] * 3)
        with redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as error:
            tool.main(["--limit", "-1", str(FIRST)])
        self.assertEqual(error.exception.code, 2)


if __name__ == "__main__":
    unittest.main()
