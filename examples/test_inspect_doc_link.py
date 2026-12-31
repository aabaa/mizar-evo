"""Run with python3 -I examples/test_inspect_doc_link.py. No Doc generation."""

from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
import unittest


class InspectLink(unittest.TestCase):
    def setUp(self):
        temporary = TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name) / "portable"
        self.index = self.root / "site" / "index.html"
        self.index.parent.mkdir(parents=True)

    def inspect(self, *args, status=0, location=None):
        result = subprocess.run(
            [sys.executable, "-I", Path(__file__).with_name("inspect_doc_link.py"),
             *(location or [self.root, "site"]), *args],
            capture_output=True, text=True, timeout=5,
        )
        self.assertEqual(result.returncode, status, result)
        self.assertNotIn("Traceback", result.stderr)
        return result.stdout + result.stderr

    def test_page_alone(self):
        self.index.write_text("""
            <a href="#source-42">Alias</a><a href="../unit/caf%C3%A9.miz">Text</a>
            <a href="https://docs.invalid/start">Web</a>
            <a href="index.html#caf%C3%A9">Module</a>
            <section id="café"><div id="source-42"></div></section>
        """, encoding="utf-8")
        self.assertEqual(self.inspect("--list").splitlines(), [
            "Link inspection only. Declaration identity unavailable.",
            "1  unique page target  '#source-42'",
            "2  source required  '../unit/caf%C3%A9.miz'",
            "3  external (unopened)  'https://docs.invalid/start'",
            "4  unique page target  'index.html#caf%C3%A9'",
        ])

    def test_independent_expectations(self):
        # Both destinations exist. An unnumbered link and its surrounding
        # text can change together without disturbing any numbered anchor.
        for unit in ("east", "west"):
            (self.root / f"{unit}.miz").touch()
        html = """
            <div id="source-8"><a href="../east.miz">east.miz:6</a></div>
            <div id="source-9"><a href="../west.miz">west.miz:6</a></div>
            <a id="access-source-8-2" href="#source-8">Via</a>
            <a id="access-source-9-2" href="#source-9">Via</a>
            <a href="#source-8">Via</a>
            <nav><a href="#access-source-8-2">Workspace</a></nav>
            <p>Imported <a href="../east.miz">Via</a> · Source: east.miz:6</p>
        """
        self.index.write_text(html, encoding="utf-8")
        self.assertIn("unique page target", self.inspect("--expect", "6", "#access-source-8-2"))
        self.assertIn("source required", self.inspect("--expect", "7", "../east.miz"))
        for number, expected, changed in [
            ("5", "#source-8", "#source-9"),
            ("5", "#source-8", "index.html#source-8"),
            ("6", "#access-source-8-2", "#access-source-9-2"),
            ("7", "../east.miz", "../west.miz"),
            ("7", "../east.miz", "../%65ast.miz"),
        ]:
            with self.subTest(number=number, changed=changed):
                before, after = html.rsplit(expected, 1)
                self.index.write_text(before + changed + after.replace("east", "west"),
                                      encoding="utf-8")
                self.assertIn("unexpected destination",
                              self.inspect("--expect", number, expected, status=1))

    def test_mixed_results(self):
        self.index.write_text("""
            <a href="#twin"></a><i id="twin"></i><b id="twin"></b>
            <a href="#nowhere"></a><a href="other.html#here"></a>
            <a href="./#here"></a><a href="#%68ere"></a><a href="#%FF"></a>
            <a href="#here"></a><div id="here"></div>
        """, encoding="utf-8")
        results = self.inspect("--list", status=1)
        self.assertIn("1  ambiguous", results)
        self.assertEqual(results.count("  broken"), 5)
        self.assertIn("7  unique page target", results)
        self.assertIn("ambiguous", self.inspect("--expect", "1", "#twin", status=1))
        self.assertIn("unique page target", self.inspect("--expect", "7", "#here"))
        self.assertIn("missing link occurrence", self.inspect("--expect", "0", "#here", status=1))

    def test_export_boundary(self):
        (self.root / "jump").symlink_to(self.root)
        (self.root / "leaf.miz").symlink_to(self.root / "missing")
        paths = ["../jump/nested.miz", "../leaf.miz", "../../lost.miz",
                 "../%252E%252E/lost.miz", "../unit%2Flost.miz", "../unit%5Clost.miz",
                 "../unit/../lost.miz", "file:///private.miz", "/absolute.miz"]
        self.index.write_text("".join(f'<a href="{path}"></a>' for path in paths))
        self.assertEqual(self.inspect("--list", status=1).count("  broken"), len(paths))
        self.index.write_text('<a href="unit.miz">Source</a>')
        alias = self.root.parent / "via"
        alias.symlink_to(self.root.parent)
        via = [alias / "portable", "site"]
        self.assertIn("inspection failed", self.inspect("--list", status=1, location=via))
        self.index.write_text('<base href="//elsewhere.invalid/"><a href="unit.miz"></a>')
        self.assertIn("unexpected base", self.inspect("--list", status=1))

    def test_vendor_dependency(self):
        href = "../.vendor/pkg/src/lib.miz"
        invalid = ["../.vendor/./pkg/src/lib.miz", "../.vendor/../pkg/src/lib.miz",
                   "../.vendor/%2E%2E/pkg/src/lib.miz", "../.vendor/pkg/src/.lib.miz"]
        self.index.write_text("".join(f'<a href="{path}"></a>' for path in [href, *invalid]))
        self.assertIn(f"1  source required  '{href}'", self.inspect("--expect", "1", href))
        self.assertEqual(self.inspect("--list", status=1).splitlines()[2:], [
            f"{i}  broken  '{path}'" for i, path in enumerate(invalid, 2)
        ])

    def test_flat_index(self):
        flat = [self.index.parent]
        self.index.write_text('<a href="unit.miz"></a><a href="../unit.miz"></a>')
        self.assertIn("source required", self.inspect("--expect", "1", "unit.miz", location=flat))
        self.assertIn("broken", self.inspect("--expect", "2", "../unit.miz",
                                             location=flat, status=1))
        (self.root / "index.html").symlink_to(self.index)
        self.assertIn("regular index", self.inspect("--list", location=[self.root], status=1))


if __name__ == "__main__":
    unittest.main(verbosity=2)
