"""Save and compare diagnostics from the adjacent coast workspace."""

import json
from pathlib import Path
import subprocess
import sys


def unique_fields(pairs):
    fields = dict(pairs)
    if len(fields) != len(pairs):
        raise ValueError("duplicate JSON field")
    return fields


def read(path):
    return json.loads(path.read_bytes(), object_pairs_hook=unique_fields)


def compare(action, directory):
    metadata = directory / "metadata.json"
    if action == "save":
        root = Path(__file__).resolve().parent / "coast"
        directory.mkdir()
        metadata.write_bytes(subprocess.check_output(
            ["cargo", "metadata", "--format-version", "1", "--no-deps", "--locked", "--offline"],
            cwd=root,
        ))

    # This example has only explicitly marked Mizar workspace members.
    cargo = read(metadata)
    packages = cargo["packages"]
    names = sorted(p["name"] for p in packages)
    ids = [p["id"] for p in packages]
    if (names != ["chart", "charts"] or len(set(ids)) != len(ids)
            or not all(isinstance(i, str) and i for i in ids)
            or sorted(ids) != sorted(cargo["workspace_members"])
            or any(p["metadata"]["mizar"]["edition"] != "2026" for p in packages)):
        raise ValueError("missing or ambiguous coast members")

    command = ["cargo", "mizar", "diagnostics", "--locked", "--offline",
               "--message-format", "json"]
    selectors = [["--workspace"]] + [["--package", n] for n in [*names, "char"]]
    expected = {directory / f"{i}.{ext}" for i in range(len(selectors))
                for ext in ("run", "json", "stderr")}
    if action == "show" and set(directory.iterdir()) != expected | {metadata}:
        raise ValueError("incomplete or extra capture files")
    rows = []
    for i, selector in enumerate(selectors):
        argv = command + selector
        record = directory / f"{i}.run"
        stdout = directory / f"{i}.json"
        if action == "save":
            run = subprocess.run(argv, cwd=root, capture_output=True)
            stdout.write_bytes(run.stdout)
            (directory / f"{i}.stderr").write_bytes(run.stderr)
            record.write_text(json.dumps({"argv": argv, "exit": run.returncode}) + "\n")

        saved = read(record)
        status = read(stdout)
        code = saved["exit"]
        error = status["error"]
        if (saved["argv"] != argv or type(code) is not int or code not in (0, 1)
                or type(status["schema_version"]) is not int or status["schema_version"] != 1
                or status["kind"] != "command_finished" or status["command"] != "diagnostics"
                or status["success"] is not (code == 0)
                or (code == 0 and error is not None)
                or (code == 1 and not (isinstance(error, str) and error.strip()))):
            raise ValueError(f"inconsistent diagnostics for {selector}")
        selected = names if selector == ["--workspace"] else [n for n in names if n == selector[1]]
        if (error == "expected a matching Mizar workspace member") != (not selected):
            raise ValueError(f"inconsistent member selection for {selector}")
        rows.append(f"{' '.join(selector)}  selected={','.join(selected) or '(none)'}  "
                    f"exit={code}  {error or 'success'}")
    print(*rows, sep="\n")


if __name__ == "__main__":
    if len(sys.argv) != 3 or sys.argv[1] not in ("save", "show"):
        sys.exit("usage: python3 compare.py save|show DIRECTORY")
    try:
        compare(sys.argv[1], Path(sys.argv[2]))
    except (OSError, subprocess.CalledProcessError, ValueError, KeyError, TypeError) as exc:
        sys.exit(f"comparison unavailable: {exc}")
