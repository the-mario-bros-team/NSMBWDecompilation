"""Coverage report regressions using synthetic tables and frontend records."""

import codecs
import runpy
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch


TOOL = Path(__file__).with_name("phase_coverage_report.py")
sweep_report = runpy.run_path(str(TOOL))["sweep_report"]
CLEAN = "native body 0x80abcdef: validated=2 failed=0 inconclusive=1"


class NameTableTests(unittest.TestCase):
    def test_dol_counts_only_proven_names(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            table = Path(directory) / "phase1-dol-names.tsv"
            table.write_text(
                "address\tcurrent_name\tproven_name\tfile\tevidence\n"
                "0x80000000\tfirst\tFirst\ta.rs\tmap\n"
                "0x80000004\tsecond\t  \tb.rs\t\n",
                encoding="utf-8",
            )
            report = runpy.run_path(str(TOOL))["optional_name_table"](table)
            self.assertEqual(report, {"rows": 2, "named_rows": 1, "name_rate": 0.5})


class HookInventoryTests(unittest.TestCase):
    def test_default_registration_matches_install_rules(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            hooks = root / "crates/native-hooks/src"
            hooks.mkdir(parents=True)
            (hooks / "lib.rs").write_text(
                "const GATED: &[u32] = &[0x8000_0001];\n"
                "const HAND_GATED: &[T] = &[(0x8000_0002, h), (0x8000_0003, h)];\n"
                "const EXCLUDED: &[u32] = &[0x8000_0003, 0x8000_0004];\n"
                "const HAND: &[T] = &[(0x8000_0005, h)];\n"
                "const OTHER: &[u32] = &[0x8000_0006];\n",
                encoding="utf-8",
            )
            (hooks / "generated_untabled.rs").write_text(
                "pub const BODIES: &[T] = &[(0x8000_0001, a), (0x8000_0007, b)];\n"
                "pub const REL_BODIES: &[T] = &[(0x8060_0008, 2, 0x0000_0009, c)];\n",
                encoding="utf-8",
            )
            (hooks / "generated.rs").write_text(
                "pub const BODIES: &[T] = &[(0x8000_0004, d), (0x8000_000A, e), (0x8000_0002, h)];\n"
                "pub const REL_BODIES: &[T] = &[];\n",
                encoding="utf-8",
            )
            count = runpy.run_path(str(TOOL))["hooked_by_system"]
            ledger = [{"address": f"800000{i:02x}", "module": str(i)} for i in range(1, 11)]
            with patch.dict(count.__globals__, ROOT=root):
                self.assertEqual(count(ledger), {"1": 1, "2": 1, "5": 1, "10": 1, "d_basesNP (unmapped ledger)": 1})


class SweepReportTests(unittest.TestCase):
    def test_saved_live_pcs_merge_with_logs_without_inflating_counts(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            base, extra = root / "base.txt", root / "extra.txt"
            base.write_text("# v37\n0x80004040\n0x80ABCDEC\n", encoding="utf-8-sig")
            extra.write_text("0x80abcdec\n\n0x80004044\n", encoding="utf-8")
            (root / "case.log").write_text(
                "native body 0x80004040: validated=1 failed=0 inconclusive=0\n",
                encoding="utf-8",
            )
            result = sweep_report([root], [base, extra])
            self.assertEqual(result["addresses"], ["0x80004040", "0x80004044", "0x80abcdec"])
            self.assertEqual(result["log_files"], 1)
            self.assertEqual(sweep_report([], [extra])["log_files"], 0)

    def test_invalid_saved_pc_reports_line_number(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            table = Path(directory) / "live.txt"
            for value in ("0x80004040 other", "0x80004041", "0x00000000", "0x8000404"):
                with self.subTest(value=value):
                    table.write_text("# header\n" + value, encoding="utf-8")
                    with self.assertRaisesRegex(ValueError, "live.txt:2"):
                        sweep_report([], [table])

    def test_bom_marked_logs(self) -> None:
        for bom, encoding in (
            (codecs.BOM_UTF8, "utf-8"),
            (codecs.BOM_UTF16_LE, "utf-16-le"),
            (codecs.BOM_UTF16_BE, "utf-16-be"),
        ):
            with self.subTest(encoding=encoding), tempfile.TemporaryDirectory() as directory:
                root = Path(directory)
                (root / "course.log").write_bytes(bom + (CLEAN + "\r\n").encode(encoding))
                self.assertEqual(sweep_report([root])["addresses"], ["0x80abcdef"])

    def test_only_complete_single_line_records_count(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "broken.log").write_text(
                "native body 0x80000000: validated=1\nfailed=0 inconclusive=0\n"
                "native body 0x80000004: validated=1 failed=0 inconclusive=0x\n"
                "native body 0x80000008: validated=1 failed=0 inconclusive=0 failed=1\n",
                encoding="utf-8",
            )
            self.assertEqual(sweep_report([root])["addresses"], [])

    def test_clean_addresses_are_unique_across_logs(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "first.log").write_text(
                "native bodies: 3 switched, lockstep validated=3 failed=1 inconclusive=3\n"
                f"{CLEAN}\n"
                "native body 0x80000000: validated=0 failed=0 inconclusive=2\n"
                "native body 0x80000004: validated=1 failed=1 inconclusive=0\n",
                encoding="utf-8",
            )
            (root / "second.log").write_bytes(
                b"native body 0x80ABCDEF: validated=1 failed=0 inconclusive=0\r\n"
                b"native body 0x80000008: validated=1 failed=0 inconclusive=0"
            )
            result = sweep_report([root])
        self.assertEqual(
            result,
            {
                "addresses": ["0x80000008", "0x80abcdef"],
                "log_files": 2,
                "unique_validated_addresses": 2,
                "denominator": 39_233,
                "coverage": 2 / 39_233,
            },
        )


if __name__ == "__main__":
    unittest.main()
