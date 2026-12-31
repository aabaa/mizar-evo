"""Show which reported endpoint pairs each policy rule shares on each side.

    python3 -I -B examples/analysis_rule_overlap.py --sealed DIRECTORY INDEX_SHA256

Use the trusted immutable capture and original index digest described in
analysis_rule_changes.py. Positions are 1-based within each manifest array.
Unique means one reporting rule on that side. Shared means multiple positions
or occurrences with unresolved origins. Each unknown row counts separately,
without assigning it to a declaration. Empty lists mean no attributed rows.
Limits have no endpoint pair. Witnesses show only the reported paths.
Overlap cannot establish that deleting a rule or import is safe.
"""

from collections import defaultdict
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from analysis_rule_changes import canonical, compare
from analysis_rule_endpoints import endpoints


def overlap(comparison):
    if comparison["basis"] != "saved policy edit":
        raise ValueError("expected a sealed policy edit")
    report = endpoints(comparison)
    result = {"basis": report["basis"]}
    for side in ("before", "after"):
        policy = comparison[side]["policy"]
        rules = {
            (kind, i): {"origin": {"kind": kind, "index": i}, "declaration": rule,
                        "unique": [], "shared": [], "targetless": []}
            for kind in ("deny", "allow", "limit")
            for i, rule in enumerate(policy.get(kind, []), 1)
        }
        unknown = {"unique": [], "shared": [], "targetless": []}

        def position(row):
            origin = row["origin"]
            return None if origin == "unknown" else (origin["kind"], origin["index"])

        for row in report["targetless"][side]:
            key = position(row)
            (unknown if key is None else rules[key])["targetless"].append(row)

        pairs = report["both"] + report[side + "_only"]
        for pair in sorted(pairs, key=lambda p: (p["source"], p["target"])):
            groups = defaultdict(list)
            for row in pair[side]:
                groups[position(row)].append(row)
            shared = len(groups) > 1 or len(groups.get(None, ())) > 1
            for key, rows in groups.items():
                entry = unknown if key is None else rules[key]
                entry["shared" if shared else "unique"].append(
                    {"source": pair["source"], "target": pair["target"], "rows": rows}
                )
        result[side] = {**report[side], "rules": list(rules.values()), "unknown": unknown}
    return result


if __name__ == "__main__":
    if len(sys.argv) != 4 or sys.argv[1] != "--sealed":
        sys.exit("Expected --sealed DIRECTORY INDEX_SHA256")
    try:
        print(canonical(overlap(compare(sys.argv[1:]))))
    except (OSError, KeyError, ValueError, TypeError, IndexError, AttributeError) as error:
        sys.exit(f"Cannot compare rule overlap: {error}")
