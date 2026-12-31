"""Compare reported policy violation endpoints in trusted, immutable captures.

    python3 -I -B examples/analysis_rule_endpoints.py --sealed DIRECTORY INDEX_SHA256

Use the original paired-inputs.json digest and layout in analysis_rule_changes.py.
The three sets compare full (source, target) identities. Each side lists its
original 1-based violation rows in order. rule_change describes that occurrence
only. A removed rule can still have its endpoints in both reports. Newly
reported pairs do not imply new imports. Targetless limits count separately.
"""

from collections import defaultdict
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from analysis_rule_changes import canonical, compare


def endpoints(comparison):
    result = {"basis": comparison["basis"], "targetless": {}}
    pairs = {}
    for side in ("before", "after"):
        rows = []
        for change in ("retained", "removed", "added", "route_changed"):
            for match in comparison[change]:
                if (row := match[side]) is not None:
                    rows.append({**row, "rule_change": change})

        grouped = defaultdict(list)
        limits = []
        for row in sorted(rows, key=lambda r: r["row"]):
            if row["target"] is None:
                limits.append(row)
            else:
                grouped[row["source"], row["target"]].append(row)
        pairs[side] = grouped
        result["targetless"][side] = limits
        result[side] = {"graph_id": comparison[side]["graph_id"], "violations": len(rows),
                        "endpoint_pairs": len(grouped), "targetless": len(limits)}

    before, after = pairs["before"].keys(), pairs["after"].keys()
    for name, keys in (("both", before & after), ("before_only", before - after),
                       ("after_only", after - before)):
        result[name] = [
            {"source": src, "target": dst,
             "before": pairs["before"].get((src, dst), []),
             "after": pairs["after"].get((src, dst), [])}
            for src, dst in sorted(keys)
        ]
    return result


if __name__ == "__main__":
    if len(sys.argv) != 4 or sys.argv[1] != "--sealed":
        sys.exit("Expected --sealed DIRECTORY INDEX_SHA256")
    try:
        print(canonical(endpoints(compare(sys.argv[1:]))))
    except (OSError, KeyError, ValueError, TypeError, IndexError, AttributeError) as error:
        sys.exit(f"Cannot compare endpoints: {error}")
