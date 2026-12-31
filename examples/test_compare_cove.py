"""Run with python3 -B examples/test_compare_cove.py from the repository root."""

import json
from pathlib import Path
import subprocess
import sys
import unittest

from compare_cove import compare, difference, project


COVE = Path(__file__).with_name("cove.jsonl").read_bytes()
_, opened, _, changed, _ = [json.loads(line)["params"] for line in COVE.splitlines()]
V12 = opened["textDocument"]["text"]
V13 = changed["contentChanges"][0]["text"]


class CoveTests(unittest.TestCase):
    def test_explicit_rows_in_both_orders(self):
        for row, word, offsets in [
            ("1", "definition", "raw bytes 42..52  loaded bytes 38..48"),
            ("2", "export", "raw bytes 71..77  loaded bytes 66..72"),
        ]:
            result = compare(COVE, ["12", row, "13", "1"])
            self.assertIn(offsets, result)
            self.assertIn(f'selected "{word}"', result)
            self.assertIn("raw bytes 63..70  loaded bytes 59..66", result)
            self.assertIn('selected "theorem"', result)
            self.assertTrue(result.endswith("positions and selected text differ"))
            self.assertNotRegex(result, r"/|snapshot|\bid\b")
            reverse = compare(COVE, ["13", "1", "12", row])
            self.assertLess(reverse.index('"theorem"'), reverse.index(f'"{word}"'))

    def test_require_both_selections_and_exact_bytes(self):
        def reject(capture, args):
            script = Path(__file__).with_name("compare_cove.py")
            result = subprocess.run(
                [sys.executable, "-I", "-B", script, *args.split()],
                input=capture, capture_output=True, timeout=5,
            )
            self.assertEqual(result.returncode, 1)
            self.assertEqual(result.stdout, b"")
            self.assertEqual(result.stderr, b"unknown\n")

        for args in ["12 1", "12 1 12 2", "12 0 13 1", "12 1 13 2", "/private 1 13 1"]:
            reject(COVE, args)
        for invalid in [COVE[:-1], COVE + b"\n", COVE.replace(b"Reef", b"reef")]:
            reject(invalid, "12 1 13 1")

    # Arithmetic probes on the saved buffers, separate from published rows.
    def test_positions_and_text_are_independent(self):
        def pick(text, line, start, end):
            span = (line, start), (line, end)
            return span, project(text, *span)[0]

        exports = difference(pick(V12, 3, 0, 6), pick(V13, 1, 0, 6))
        self.assertEqual(exports, "only positions differ (equal selected text)")
        space_tab = difference(pick(V12, 3, 21, 22), pick(V13, 3, 21, 22))
        self.assertEqual(space_tab, "selected text differs at equal positions")
        theorem = difference(pick(V12, 3, 22, 29), pick(V13, 3, 22, 29))
        self.assertEqual(theorem, "positions and selected text equal")

    def test_raw_boundaries(self):
        selected, lines = project(V12, (1, 19), (3, 17))
        self.assertEqual(
            selected, "\u0301 =::\tdefinition end;\r\n:: low tide\nexport Bay ::= 🐟"
        )
        self.assertIn("raw bytes 35..90  loaded bytes 31..85", lines)
        self.assertIn("scalar (1-based) 2:19..4:17", lines)
        self.assertIn(r'LSP 0 "\ufeff:: Lagoon\r\n"', lines)
        eol, context = project(V12, (1, 40), (2, 0))
        self.assertEqual(eol, "\r\n")
        self.assertEqual(context[-1], r'LSP 2 ":: low tide\n"')
        self.assertEqual(project(V13, (0, 10), (1, 0))[0], "\n")
        _, after_bom = project(V12, (0, 1), (0, 1))
        self.assertIn("raw bytes 3..3  loaded bytes 0..0", after_bom)
        _, eof = project(V12, (5, 0), (5, 0))
        self.assertIn("raw bytes 125..125  loaded bytes 119..119", eof)
        for start, end in [
            ((0, 0), (0, 1)), ((1, 17), (1, 18)), ((3, 0), (3, 16)),
            ((1, 41), (2, 0)), ((3, 1), (3, 0)), ((5, 0), (5, 1)), ((6, 0), (6, 0)),
        ]:
            with self.assertRaises(ValueError):
                project(V12, start, end)


if __name__ == "__main__":
    unittest.main()
