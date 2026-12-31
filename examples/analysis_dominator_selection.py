"""Compare raw deps-check violations against the matching deps graph (Python 3.9+).

    python3 -I -B examples/analysis_dominator_selection.py graph.json check.json 1 2 3

Use the two original JSON captures, even when the policy check exited 1.
Numbers are distinct one-based positions in check.json's violations in any
order. Select at least two rows with witness interiors. Only those rows
form the denominator, once per rule occurrence even for identical paths.
Selected direct witnesses and count limits are listed separately.

Mandatory means required on every route for that row in this closure.
An absent module contributes neither a requirement nor a bypass. Each
bypass avoids one module. The captures cannot authenticate the snapshot
or predict the effects of edits.
"""

import json
from pathlib import Path
import re
import runpy
import sys


def compare(graph, check, numbers):
    # Load the sibling even under -I. Compute all bypasses in one paired query.
    reader = runpy.run_path(str(Path(__file__).resolve().with_name("analysis_consumers.py")))
    report = reader["policy_index"](graph, check, dominators=True)
    rows = report["violations"]
    if (len(numbers) < 2 or len(set(numbers)) != len(numbers)
            or any(type(n) is not int or not 1 <= n <= len(rows) for n in numbers)):
        raise ValueError("select at least two distinct violation numbers in range")

    selected, count_only, direct_only = [], [], []
    modules = {}
    for n in sorted(numbers):
        row = rows[n - 1]
        record = {"violation": n, "rule": row["rule"], "source": row["source"],
                  "target": row["target"], "witness": row["witness"]}
        if row["witness"] is None:
            count_only.append(record)
        elif not row["intermediates"]:
            direct_only.append(record)
        else:
            selected.append(record)
        for item in row["intermediates"]:
            key = item["module"]
            entry = modules.setdefault(key, {
                "module": key, "mandatory_for": [], "present_but_avoidable": [],
            })
            if item["mandatory_on_all_routes"]:
                entry["mandatory_for"].append(n)
            else:
                entry["present_but_avoidable"].append({
                    "violation": n, "avoiding_path": item["avoiding_path"],
                })

    if len(selected) < 2:
        raise ValueError("select at least two violations with intermediate modules")
    groups = {"mandatory_for_all": [], "mandatory_for_some": [], "avoidable_only": []}
    for entry in modules.values():
        count = len(entry["mandatory_for"])
        if count == len(selected):
            groups["mandatory_for_all"].append(entry)
        elif count:
            groups["mandatory_for_some"].append(entry)
        else:
            groups["avoidable_only"].append(entry)
    return {
        "graph_id": report["graph_id"], "scope": report["scope"],
        "denominator": len(selected), "selected": selected,
        "count_only": count_only, "direct_only": direct_only, **groups,
    }


if __name__ == "__main__":
    if len(sys.argv) < 5 or any(not re.fullmatch(r"[1-9][0-9]*", n) for n in sys.argv[3:]):
        sys.exit("usage: analysis_dominator_selection.py GRAPH CHECK NUMBER NUMBER [NUMBER ...]")
    try:
        result = compare(sys.argv[1], sys.argv[2], [int(n) for n in sys.argv[3:]])
        print(json.dumps(result, indent=2))
    except (OSError, ValueError, KeyError, TypeError, RecursionError) as error:
        sys.exit(f"cannot compare violations: {error}")
