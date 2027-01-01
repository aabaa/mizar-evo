"""Read one saved diagnostics directory against an independent original record."""

import hashlib
import json
from pathlib import Path
import re
import stat
import sys

from compare import unique_fields


COMMAND = ["cargo", "mizar", "diagnostics", "--locked", "--offline", "--message-format", "json"]
NO_MEMBER = "expected a matching Mizar workspace member"


def reject_constant(value):
    raise ValueError(f"invalid JSON constant {value}")


def decode(data):
    return json.loads(data.decode("utf-8"), object_pairs_hook=unique_fields,
                      parse_constant=reject_constant)


def file_bytes(path):
    info = path.lstat()
    if not stat.S_ISREG(info.st_mode) or info.st_nlink != 1:
        raise ValueError(f"expected a regular file with no aliases: {path.name}")
    return path.read_bytes()


def read_saved(directory, original):
    if directory.is_symlink() or directory.resolve() in original.resolve().parents:
        raise ValueError("supply a separate original record")

    def checked(name, digest):
        data = file_bytes(directory / name)
        if hashlib.sha256(data).hexdigest() != digest:
            raise ValueError(f"original digest mismatch: {name}")
        return data

    record = decode(file_bytes(original))
    runs = record["runs"]
    if (set(record) != {"metadata_sha256", "runs"} or not isinstance(runs, dict)
            or not runs or any(not re.fullmatch(r"0|[1-9][0-9]*", key) for key in runs)):
        raise ValueError("expected numbered runs in the original record")
    expected = {"metadata.json"} | {f"{key}.{ext}" for key in runs
                                   for ext in ("run", "json", "stderr")}
    if {p.name for p in directory.iterdir()} != expected:
        raise ValueError("incomplete or extra capture files")

    cargo = decode(checked("metadata.json", record["metadata_sha256"]))
    packages, ids = cargo["packages"], cargo["workspace_members"]
    if (not isinstance(packages, list) or not isinstance(ids, list) or not ids
            or "version" in cargo and (type(cargo["version"]) is not int or cargo["version"] != 1)):
        raise ValueError("expected workspace metadata")
    members = {}
    names = set()
    for package in packages:
        key, name = package["id"], package["name"]
        if (not isinstance(key, str) or not key.strip() or key in members
                or not re.fullmatch(r"[a-z][a-z0-9]*(?:_[a-z0-9]+)*", name)
                or name in names or package["metadata"]["mizar"]["edition"] != "2026"):
            raise ValueError("expected distinct explicit Mizar 2026 members")
        members[key] = name
        names.add(name)
    if len(ids) != len(members) or set(ids) != members.keys():
        raise ValueError("workspace member IDs do not match packages")

    rows = []
    for key in sorted(runs, key=int):
        entry = runs[key]
        if set(entry) != {"selector", "selected_ids", "run_sha256", "json_sha256", "stderr_sha256"}:
            raise ValueError(f"incomplete or extra fields in original run {key}")
        saved = decode(checked(f"{key}.run", entry["run_sha256"]))
        status = decode(checked(f"{key}.json", entry["json_sha256"]))
        stderr = checked(f"{key}.stderr", entry["stderr_sha256"])
        selector, selected = entry["selector"], entry["selected_ids"]
        if not isinstance(selected, list) or not isinstance(selector, list):
            raise ValueError(f"expected selection arrays for run {key}")
        if selector == ["--workspace"]:
            matches = len(selected) == len(ids) and set(selected) == members.keys()
        elif (len(selector) == 2 and selector[0] == "--package"
              and isinstance(selector[1], str) and selector[1].strip()
              and not selector[1].startswith("-") and "\0" not in selector[1]):
            matches = (len(selected) == 1 and members.get(selected[0]) == selector[1]
                       or not selected and selector[1] not in names)
        else:
            raise ValueError(f"unsupported selector for run {key}")
        if not matches or saved["argv"] != COMMAND + selector:
            raise ValueError(f"selection mismatch for run {key}")

        code, error = saved["exit"], status["error"]
        if (set(saved) != {"argv", "exit"} or type(code) is not int or code not in (0, 1)
                or set(status) != {"schema_version", "kind", "command", "success", "error"}
                or type(status["schema_version"]) is not int or status["schema_version"] != 1
                or status["kind"] != "command_finished" or status["command"] != "diagnostics"
                or status["success"] is not (code == 0)
                or (code == 0 and error is not None)
                or (code == 1 and not (isinstance(error, str) and error.strip()))
                or (error == NO_MEMBER) != (not selected)):
            raise ValueError(f"inconsistent diagnostics for run {key}")
        rows.append({"run": key, "selector": selector, "selected_ids": selected,
                     "exit": code, "error": error, "stderr_bytes": len(stderr)})
    return rows


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit("usage: python3 read_saved.py DIRECTORY ORIGINAL.json")
    try:
        print(json.dumps(read_saved(Path(sys.argv[1]), Path(sys.argv[2]))))
    except (OSError, ValueError, KeyError, TypeError, RecursionError) as exc:
        sys.exit(f"comparison unavailable: {exc}")
