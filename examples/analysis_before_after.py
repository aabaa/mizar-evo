"""Compare two saved runs offline with Python 3.

At a locked package root with the release at HEAD, resolve it once.
    base=$(git rev-parse --verify 'HEAD^{commit}')
    mkdir before after
    side=before
Run these commands before the repair and again with side=after. Keep the
same base and save each exit status even when a check fails.
    cargo mizar semver-check --baseline "$base" --check --json > "$side/api.json"
    cargo mizar deps-check --all --json > "$side/policy.json"

    python3 /path/to/examples/analysis_before_after.py before after

The caller supplies the package and capture order. Only the SemVer reports
carry the Git baseline. The example's exit status covers reading the reports.
"""

import json
from pathlib import Path
import re
import sys


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"duplicate key {key!r}")
        result[key] = value
    return result


def read(path, command):
    with path.open(encoding="utf-8") as stream:
        report = json.load(stream, object_pairs_hook=unique_object)
    if (
        type(report["schema_version"]) is not int or report["schema_version"] != 1
        or report["command"] != command or report["complete"] is not True
        or type(report["success"]) is not bool
    ):
        raise ValueError(f"expected a complete v1 {command} report in {path}")
    return report


def text(value):
    if not isinstance(value, str) or not value.strip():
        raise ValueError("expected nonempty text")
    return value


def rows(value):
    if not isinstance(value, list):
        raise ValueError("expected an array")
    return value


def capture(directory):
    api = read(directory / "api.json", "semver-check")
    policy = read(directory / "policy.json", "deps-check")
    if not re.fullmatch(r"[0-9a-f]{40}(?:[0-9a-f]{24})?", api["commit"]):
        raise ValueError("expected full Git commit")
    baseline = {"commit": api["commit"], "version": text(api["baseline"])}
    if type(api["sufficient"]) is not bool:
        raise ValueError("missing bump verdict")
    for field in ("candidate", "required_bump", "minimum_version"):
        text(api[field])

    # The producer pairs by more than the displayed element. Reject even
    # different diagnostics sharing a label within one capture.
    elements = set()
    for change in rows(api["changes"]):
        for field in ("element", "code", "change", "bump"):
            text(change[field])
        if change["element"] in elements:
            raise ValueError("ambiguous change element")
        elements.add(change["element"])

    if not re.fullmatch(r"[0-9a-f]{64}", policy["graph_id"]):
        raise ValueError("expected full graph_id")
    if type(policy["policy_active"]) is not bool:
        raise ValueError("missing policy status")
    text(policy["scope"])
    selected = [text(m["module"]) for m in rows(policy["modules"])]
    if len(set(selected)) != len(selected):
        raise ValueError("duplicate selected module")
    seen = set()
    for violation in rows(policy["violations"]):
        source, target = text(violation["source"]), violation["target"]
        route = violation["witness"]
        if target is None:
            if route is not None:
                raise ValueError("unexpected route for a limit")
        else:
            path = [text(node) for node in rows(route)]
            if len(path) < 2 or path[0] != source or path[-1] != text(target):
                raise ValueError("invalid witness endpoints")
        # A different witness cannot disambiguate two otherwise identical rows.
        key = (source, text(violation["rule"]), target)
        if source not in selected or key in seen:
            raise ValueError("unselected source or duplicate violation")
        seen.add(key)

    return baseline, api, {**policy, "selected": selected}


if len(sys.argv) != 3:
    sys.exit("usage: analysis_before_after.py BEFORE_DIR AFTER_DIR")
try:
    before, after = map(Path, sys.argv[1:])
    if before.samefile(after):
        raise ValueError("expected two capture directories")
    baseline, api1, policy1 = capture(before)
    other, api2, policy2 = capture(after)
    if baseline != other:
        raise ValueError("different Git baseline commit or version")
except (OSError, ValueError, KeyError, TypeError) as error:
    sys.exit(f"cannot compare reports: {error}")

print(json.dumps({
    "git_baseline": baseline,
    "view": "Parallel reports. Element labels can hide distinct declarations. "
            "Schema v1 lacks policy identity even for the same scope. "
            "Each graph_id identifies a snapshot and graph, separate from Git.",
    "semver-check": {
        k: {"before": api1[k], "after": api2[k]}
        for k in ("candidate", "required_bump", "minimum_version", "sufficient", "success", "changes")
    },
    "deps-check": {
        k: {"before": policy1[k], "after": policy2[k]}
        for k in ("scope", "graph_id", "policy_active", "success", "selected", "violations")
    },
}, indent=2))
