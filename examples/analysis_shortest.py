"""Inspect one shortest import route in a trusted deps capture (Python 3.9+).

    cargo mizar deps --all --json > graph.json && jq -r '.edges | keys[]' graph.json
    python3 /path/to/examples/analysis_shortest.py graph.json "$from" "$to" 2

Copy two full versioned keys from the list into from and to. The optional
1-based rank selects a route in canonical path then full key order at each
fork (default first). With --file, both keys must be in that saved closure.
Equal keys give one zero-hop route. An unreachable pair has count zero
and null distance, intermediates and route. It has no selectable rank.
A combined import and re-export is one hop. Count distinct module sequences
with Python integers. Counts and ranks are decimal strings for JSON readers
with limited precision. A decimal conversion limit fails the query explicitly.

Only shortest routes determine mandatory intermediates. A longer route
might bypass them. This offline query cannot authenticate the snapshot,
infer declaration use or decide policy. Use deps-check for a verdict.
"""

import json
import re
import sys

from analysis_consumers import read_graph


if len(sys.argv) not in (4, 5):
    sys.exit("usage: analysis_shortest.py REPORT FULL_SOURCE_ID FULL_TARGET_ID [RANK]")
filename, source, target = sys.argv[1:4]
try:
    report, selected, distance, steps = read_graph(filename, target)
    if source not in report["edges"]:
        raise ValueError("expected an exact versioned source key in this closure")
    if report["violations"] != [] or type(report["policy_active"]) is not bool:
        raise ValueError("inconsistent deps report")
except (OSError, ValueError, KeyError, TypeError) as error:
    sys.exit(f"unknown reachability: {error}")

result = {
    "graph_id": report["graph_id"], "scope": report["scope"],
    "selected_file_module": next(iter(selected)) if report["scope"] != "all" else None,
    "source": source, "source_selected": source in selected,
    "target": target, "target_selected": target in selected,
    "reachable": source in distance,
    "distance": distance.get(source), "shortest_count": "0",
    "mandatory_intermediates": None, "rank": None, "route": None,
    "note": "Shortest module routes in the saved closure only. No policy verdict.",
}
if source not in distance:
    if len(sys.argv) == 5:
        sys.exit("target unreachable in this closure, no rank available")
else:
    # Each next module owns a contiguous block of routes of its suffix size.
    counts = {target: 1}
    for node, choices in steps.items():
        if node != target:
            counts[node] = sum(counts[n] for n in choices)
    raw = sys.argv[4] if len(sys.argv) == 5 else "1"
    if not re.fullmatch(r"[1-9][0-9]*", raw):
        sys.exit("expected a positive decimal route rank")
    try:
        rank = int(raw)
        result["shortest_count"] = str(counts[source])
    except ValueError:
        sys.exit("route rank or count exceeds Python's decimal conversion limit")
    if rank > counts[source]:
        sys.exit("rank exceeds shortest route count")
    result["rank"] = raw
    route = [{"module": source}]
    mandatory = []
    layer = {source}
    node = source
    while node != target:
        # Every shortest route visits exactly one node per distance layer.
        layer = {n for parent in layer for n in steps[parent]}
        if len(layer) == 1 and target not in layer:
            mandatory.extend(layer)
        for n in steps[node]:
            if rank <= counts[n]:
                route.append({"module": n, "via": report["edges"][node][n]})
                node = n
                break
            rank -= counts[n]
    result["mandatory_intermediates"] = mandatory
    result["route"] = route

print(json.dumps(result, indent=2))
