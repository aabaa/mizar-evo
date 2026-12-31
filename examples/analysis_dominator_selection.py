"""Compare violations in one trusted, unedited --dominators result (Python 3.9+).

    python3 examples/analysis_dominator_selection.py dominators.json 1 2

Numbers are one-based positions in violations. Select at least two distinct
rows with intermediate modules. Each row counts once, even for shared paths.
Mandatory means required on every route for that row. The denominator is
the whole selection. A module absent from a witness contributes neither a
requirement nor a recorded detour. Detours avoid one module at a time.
Only the saved closure is described. This file cannot verify graph edges.
"""

import json
import re
import sys


def unique_object(pairs):
    obj = dict(pairs)
    if len(obj) != len(pairs):
        raise ValueError("duplicate JSON key")
    return obj


def check_path(path, row):
    if (not isinstance(path, list) or len(path) < 3
            or any(not isinstance(key, str) or not key.strip() for key in path)
            or len(set(path)) != len(path)
            or path[0] != row["source"] or path[-1] != row["target"]):
        raise ValueError("expected a simple path with intermediates and matching endpoints")


def compare(report, numbers):
    rows = report["violations"]
    if (not isinstance(rows, list) or not re.fullmatch(r"[0-9a-f]{64}", report["graph_id"])
            or not isinstance(report["scope"], str) or not report["scope"].strip()):
        raise ValueError("expected a saved --dominators result")
    if (len(numbers) < 2 or len(set(numbers)) != len(numbers)
            or any(n < 1 or n > len(rows) for n in numbers)):
        raise ValueError("select at least two distinct violation numbers in range")

    selected = []
    modules = {}
    for n in sorted(numbers):
        row = rows[n - 1]
        path, items = row["witness"], row["intermediates"]
        check_path(path, row)
        rule = row["rule"]
        if (not isinstance(rule, str) or not rule.startswith(("deny ", "allow union "))
                or not isinstance(items, list) or [i["module"] for i in items] != path[1:-1]):
            raise ValueError("expected the exact witness intermediates of a path violation")
        selected.append({"violation": n, "rule": rule, "source": row["source"],
                         "target": row["target"], "witness": path})
        for item in items:
            key, detour = item["module"], item["avoiding_path"]
            if detour is not None:
                check_path(detour, row)
                if key in detour or len(detour) < len(path):
                    raise ValueError("inconsistent avoiding path")
            shortest = detour is None or len(detour) > len(path)
            if (item["mandatory_on_all_routes"] is not (detour is None)
                    or item["mandatory_on_all_shortest"] is not shortest):
                raise ValueError("inconsistent route requirements")
            entry = modules.setdefault(key, {
                "module": key, "mandatory_for": [], "present_but_avoidable": [],
            })
            if item["mandatory_on_all_routes"]:
                entry["mandatory_for"].append(n)
            else:
                entry["present_but_avoidable"].append({"violation": n, "avoiding_path": detour})

    groups = {"mandatory_for_all": [], "mandatory_for_some": [], "avoidable_only": []}
    for entry in modules.values():
        count = len(entry["mandatory_for"])
        if count == len(selected):
            groups["mandatory_for_all"].append(entry)
        elif count:
            groups["mandatory_for_some"].append(entry)
        else:
            groups["avoidable_only"].append(entry)
    return {"graph_id": report["graph_id"], "scope": report["scope"], "selected": selected, **groups}


if __name__ == "__main__":
    if len(sys.argv) < 4 or any(not re.fullmatch(r"[1-9][0-9]*", n) for n in sys.argv[2:]):
        sys.exit("usage: analysis_dominator_selection.py DOMINATORS NUMBER NUMBER [NUMBER ...]")
    try:
        with open(sys.argv[1], encoding="utf-8") as stream:
            saved = json.load(stream, object_pairs_hook=unique_object, parse_constant=int)
        print(json.dumps(compare(saved, [int(n) for n in sys.argv[2:]]), indent=2))
    except (OSError, ValueError, KeyError, TypeError, RecursionError) as error:
        sys.exit(f"cannot compare violations: {error}")
