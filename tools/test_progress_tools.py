#!/usr/bin/env python3
"""Focused standard-library tests for the repository progress tools."""

from __future__ import annotations

import importlib.util
import sys
import tempfile
import unittest
from pathlib import Path


TOOLS = Path(__file__).resolve().parent
sys.dont_write_bytecode = True


def load_tool(name: str):
    spec = importlib.util.spec_from_file_location(name, TOOLS / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    assert spec and spec.loader
    spec.loader.exec_module(module)
    return module


audit = load_tool("progress_audit")
coverage = load_tool("phase_coverage_report")
sync = load_tool("check_readme_sync")


class ProgressToolTests(unittest.TestCase):
    def test_progress_audit_diff_rates_and_status_counts(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "diff.tsv"
            path.write_text("address\tstatus\n0x80000000\tpass\n0x80000004\tFAIL\n", encoding="utf-8")
            result = audit.diff_metrics(path)
        self.assertEqual(result["pass"], 1)
        self.assertEqual(result["rows"], 2)
        self.assertEqual(result["pass_rate"], 0.5)

    def test_diff_test_overlay_replaces_addresses_and_keeps_new_rows(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            base, overlay = root / "base.tsv", root / "overlay.tsv"
            base.write_text("address\tstatus\n0x80000000\tFAIL\n0x80000004\tpass\n", encoding="utf-8")
            overlay.write_text("address\tstatus\n0x80000000\tpass\n0x80000008\ttimeout\n", encoding="utf-8")
            result = coverage.diff_report(None, base, overlay)
        self.assertEqual(result["rows"], 3)
        self.assertEqual(result["status_counts"], {"pass": 2, "timeout": 1})
        self.assertAlmostEqual(result["pass_rate"], 2 / 3)

    def test_diff_test_requires_both_merge_files(self) -> None:
        with self.assertRaisesRegex(ValueError, "must be used together"):
            coverage.diff_report(None, Path("base.tsv"), None)

    def test_optional_dol_names_and_partial_closure_are_read_when_present(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            names = root / "names.tsv"
            closure = root / "closure.md"
            names.write_text("address\tchosenName\n0x80000000\tFoo\n0x80000004\t\n", encoding="utf-8")
            closure.write_text("Validated: 1,234\nRemaining: 5\n", encoding="utf-8")
            name_report = coverage.optional_name_table(names)
            closure_report = coverage.partial_closure(closure)
            missing = coverage.optional_name_table(root / "absent.tsv")
        self.assertEqual(name_report["named_rows"], 1)
        self.assertEqual(name_report["rows"], 2)
        self.assertEqual(closure_report["reported_counts"], {"Validated": 1234, "Remaining": 5})
        self.assertIsNone(missing)

    def test_native_runtime_inventory_counts_modules_and_tests(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "lib.rs").write_text("pub mod sample;\n#[cfg(test)]\nmod tests {\n#[test]\nfn works() {}\n}\n", encoding="utf-8")
            (root / "sample.rs").write_text("pub fn item() {}\n", encoding="utf-8")
            result = coverage.native_runtime_inventory(root)
        self.assertEqual(result, {"rust_files": 2, "modules": 1, "test_functions": 1, "test_modules": 1})

    def test_readme_sync_accepts_valid_links_and_ratios(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "target.md").write_text("target", encoding="utf-8")
            text = "[target][local]\n\n| Check | Progress | Count | Note |\n|---|---|---:|---|\n| Check | `█████░░░░░` 50.00% | 5 / 10 | ok |\n\n[local]: target.md\n"
            self.assertEqual(sync.validate_readme(text, root), [])

    def test_readme_sync_reports_missing_links_bad_bars_and_ratios(self) -> None:
        text = "[missing][nope]\n| Check | Progress | Count | Note |\n|---|---|---:|---|\n| Check | `██████████` 100% | 5 / 10 | ok |\n"
        errors = sync.validate_readme(text, Path.cwd())
        self.assertTrue(any("undefined reference" in error for error in errors))
        self.assertTrue(any("is 50.00%" in error for error in errors))


if __name__ == "__main__":
    unittest.main(verbosity=2)
