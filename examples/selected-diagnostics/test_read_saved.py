"""Synthetic saved inputs only. No Cargo or existing captures required."""

import hashlib
import json
from pathlib import Path
import tempfile
import unittest

from read_saved import read_saved


class SavedDiagnostics(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.directory = Path(temp.name) / "saved"
        self.directory.mkdir()
        self.original = Path(temp.name) / "original.json"
        self.metadata = {
            "workspace_members": ["id-B", "id-A"],
            "packages": [
                {"id": key, "name": name, "metadata": {"mizar": {"edition": "2026"}}}
                for key, name in [("id-A", "bay"), ("id-B", "bays")]
            ],
        }
        self.record = {"runs": {}, "metadata_sha256": self.save("metadata.json", self.metadata)}
        self.run_data = {"argv": ["cargo", "mizar", "diagnostics", "--locked", "--offline",
                                  "--message-format", "json", "--package", "bays"], "exit": 0}
        self.status = {"schema_version": 1, "kind": "command_finished",
                       "command": "diagnostics", "success": True, "error": None}
        self.row = self.record["runs"]["7"] = {
            "selector": ["--package", "bays"], "selected_ids": ["id-B"],
            "run_sha256": self.save("7.run", self.run_data),
            "json_sha256": self.save("7.json", self.status),
            "stderr_sha256": self.save("7.stderr", b"note\xff"),
        }

    def save(self, name, value):
        data = value if isinstance(value, bytes) else json.dumps(value).encode()
        (self.directory / name).write_bytes(data)
        return hashlib.sha256(data).hexdigest()

    def read(self):
        self.original.write_text(json.dumps(self.record))
        return read_saved(self.directory, self.original)

    def test_exact_selection(self):
        row, = self.read()
        self.assertEqual(row["selected_ids"], ["id-B"])
        self.assertEqual(row["selector"], ["--package", "bays"])
        self.assertEqual(row["stderr_bytes"], 5)
        self.assertEqual(row["exit"], 0)
        self.assertIsNone(row["error"])

    def test_failure_does_not_propagate_to_other_members(self):
        for key, selector, ids, error in [
            ("0", ["--workspace"], ["id-A", "id-B"], "bays: unresolved"),
            ("1", ["--package", "bay"], ["id-A"], "bays: unresolved"),
            ("2", ["--package", "ba"], [], "expected a matching Mizar workspace member"),
        ]:
            run = {"argv": self.run_data["argv"][:-2] + selector, "exit": 1}
            status = dict(self.status, success=False, error=error)
            self.record["runs"][key] = {
                "selector": selector, "selected_ids": ids,
                "run_sha256": self.save(key + ".run", run),
                "json_sha256": self.save(key + ".json", status),
                "stderr_sha256": self.save(key + ".stderr", b""),
            }
        rows = self.read()
        self.assertEqual(rows[0]["error"], rows[1]["error"])
        self.assertEqual([r["selected_ids"] for r in rows],
                         [["id-A", "id-B"], ["id-A"], [], ["id-B"]])
        self.assertEqual([r["exit"] for r in rows], [1, 1, 1, 0])
        self.record["runs"]["0"]["selected_ids"] = ["id-B", "id-B"]
        with self.assertRaisesRegex(ValueError, "selection mismatch"):
            self.read()

    def test_changed_bytes_or_absent_digest(self):
        for name, record, field in [
            ("metadata.json", self.record, "metadata_sha256"),
            ("7.run", self.row, "run_sha256"),
            ("7.json", self.row, "json_sha256"),
            ("7.stderr", self.row, "stderr_sha256"),
        ]:
            with self.subTest(name=name):
                data = (self.directory / name).read_bytes()
                self.save(name, data + b" ")
                with self.assertRaisesRegex(ValueError, "digest mismatch"):
                    self.read()
                self.save(name, data)
                digest, record[field] = record[field], None
                with self.assertRaisesRegex(ValueError, "digest mismatch"):
                    self.read()
                record[field] = digest

    def test_incomplete_or_foreign_capture(self):
        stderr = self.directory / "7.stderr"
        outside = self.directory.parent / "foreign"
        stderr.rename(outside)
        with self.assertRaisesRegex(ValueError, "capture files"):
            self.read()
        stderr.symlink_to(outside)
        with self.assertRaisesRegex(ValueError, "regular file"):
            self.read()
        stderr.unlink()
        outside.rename(stderr)
        self.save("8.run", self.run_data)
        with self.assertRaisesRegex(ValueError, "capture files"):
            self.read()
        self.original = self.directory / "original.json"
        with self.assertRaisesRegex(ValueError, "separate original"):
            self.read()

    def test_wrong_or_ambiguous_members(self):
        first, second = self.metadata["packages"]
        for change in [dict(id="id-B"), dict(name="bays"), dict(id="id-C"),
                       dict(metadata={"mizar": {"edition": "2025"}}),
                       dict(metadata={"mizar": {}}, edition="2026")]:
            with self.subTest(change=change), self.assertRaises((KeyError, ValueError)):
                data = dict(self.metadata, packages=[dict(first, **change), second])
                self.record["metadata_sha256"] = self.save("metadata.json", data)
                self.read()

    def test_selection_must_agree_with_original_argv_and_ids(self):
        for selector, ids in [
            (["--package", "bays"], ["id-A"]), (["--package", "bays"], []),
            (["--package", "bays"], ["bays"]), (["--package", "bay"], ["id-A"]),
            (["--workspace"], ["id-A", "id-B"]),
        ]:
            with self.subTest(selector=selector, ids=ids), self.assertRaisesRegex(
                    ValueError, "selection mismatch"):
                self.row.update(selector=selector, selected_ids=ids)
                self.read()

    def test_unmatched_argument_requires_exact_refusal(self):
        self.row.update(selector=["--package", "ba"], selected_ids=[])
        self.run_data["argv"][-1] = "ba"
        self.row["run_sha256"] = self.save("7.run", dict(self.run_data, exit=1))
        status = dict(self.status, success=False, error="bay: unresolved")
        self.row["json_sha256"] = self.save("7.json", status)
        with self.assertRaisesRegex(ValueError, "inconsistent"):
            self.read()
        self.row["selected_ids"] = ["id-A"]
        with self.assertRaisesRegex(ValueError, "selection mismatch"):
            self.read()

    def test_inconsistent_report_even_with_matching_digests(self):
        for change in [dict(schema_version=True), dict(command="check"), dict(kind="event"),
                       dict(success=1), dict(success=False), dict(error="failure")]:
            with self.subTest(change=change), self.assertRaisesRegex(ValueError, "inconsistent"):
                self.row["json_sha256"] = self.save("7.json", dict(self.status, **change))
                self.read()
        self.row["json_sha256"] = self.save("7.json", self.status)
        for code in [False, 1, 2]:
            with self.subTest(code=code), self.assertRaisesRegex(ValueError, "inconsistent"):
                self.row["run_sha256"] = self.save("7.run", dict(self.run_data, exit=code))
                self.read()
        self.row["json_sha256"] = self.save("7.json", b'{"success":false,"success":true}')
        with self.assertRaisesRegex(ValueError, "duplicate JSON field"):
            self.read()
