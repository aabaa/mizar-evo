"""Read saved reports offline with Python 3.

    python3 examples/analysis_before_after.py --by-element run1/api.json run2/api.json

Supply one or more unedited semver-check JSON files, one package per Git
baseline. The reader cannot authenticate the captures. A group collects
observations of a directly owned declaration under the same baseline.
Repeated rows need not represent distinct edits. The group bump covers
just those rows. Report and change indices start at zero. A null identity
marks a standalone row, including a label repeated within one report or
an export whose label can hide different origins. W0304 only describes
a version shortfall and appears separately in display_only.

To compare two runs including dependency policy instead, use directories.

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

from collections import Counter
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


def group_by_element(inputs):
    """Group ordered (file label, report) pairs from read(path, "semver-check").

    Labels are for display only. Returned entries retain the original rows.
    """
    reports, groups, display_only = [], {}, []
    for number, (path, api) in enumerate(inputs):
        try:
            commit, baseline = api["commit"], text(api["baseline"])
            if not re.fullmatch(r"[0-9a-f]{40}(?:[0-9a-f]{24})?", commit):
                raise ValueError("expected full Git commit")
            reports.append({
                "file": str(path), "commit": commit, "baseline": baseline,
                "candidate": text(api["candidate"]), "required_bump": text(api["required_bump"]),
            })
            changes = rows(api["changes"])
            counts = Counter(text(row["element"]) for row in changes)
            for index, row in enumerate(changes):
                entry = dict(report=number, index=index, row=row)
                code, change, bump = text(row["code"]), text(row["change"]), row["bump"]
                if bump not in ("MAJOR", "MINOR"):
                    raise ValueError("invalid change bump")
                if code == "W0304":
                    display_only.append(entry)
                    continue

                # For owned declarations the module in the producer's pairing
                # key is recoverable after the package name. Never split an
                # export's dotted location to guess its declaring module.
                element = row["element"]
                direct = re.fullmatch(
                    r"([a-z][a-z0-9_]*(?:\.[a-zA-Z_][a-zA-Z0-9_']*)+) "
                    r"(type-alias|predicate|functor|attribute|mode|theorem|lemma) "
                    r"([a-zA-Z_][a-zA-Z0-9_']*)", element)
                key, identity = (number, index), None
                if (
                    direct and counts[element] == 1
                    and row.keys() == {"element", "code", "change", "bump"}
                    and (code, change, bump) in {
                        ("W0301", "removed", "MAJOR"), ("W0301", "changed", "MAJOR"),
                        ("W0302", "added", "MINOR"),
                    }
                ):
                    owner, kind, name = direct.groups()
                    key = (commit, baseline, owner, kind, name)
                    identity = dict(commit=commit, baseline=baseline, owner=owner,
                                    kind=kind, name=name)
                group = groups.setdefault(key, dict(identity=identity, required_bump=bump, rows=[]))
                group["rows"].append(entry)
                if bump == "MAJOR":
                    group["required_bump"] = bump
        except (ValueError, KeyError, TypeError) as error:
            raise ValueError(f"{path}: {error}") from error
    return dict(reports=reports, groups=list(groups.values()), display_only=display_only)


def read_semver_reports(paths):
    for path in paths:
        try:
            yield path, read(path, "semver-check")
        except (OSError, ValueError, KeyError, TypeError) as error:
            raise ValueError(f"{path}: {error}") from error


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


if __name__ == "__main__":
    if sys.argv[1:2] == ["--by-element"]:
        if len(sys.argv) < 3:
            sys.exit("usage: analysis_before_after.py --by-element API_JSON ...")
        try:
            result = group_by_element(read_semver_reports(map(Path, sys.argv[2:])))
        except ValueError as error:
            sys.exit(f"cannot group changes in {error}")
        print(json.dumps(result, indent=2))
        sys.exit(0)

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
