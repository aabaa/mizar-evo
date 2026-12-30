"""Show every shortest import route to one exact module with Python 3.9+.

At a locked package root, keep a successful capture and copy a full node
key including its package suffix from the list (keys can contain spaces).

    cargo mizar deps --all --json > graph.json && jq -r '.edges | keys[]' graph.json
    python3 /path/to/examples/analysis_consumers.py graph.json 'path@version#package'

For a narrower graph, capture with --file src/example.miz instead of --all.
Selected modules are the roots of the query scope. Dependency rows include
other modules in their closure. Each consumer appears in just one group,
even when it has several shortest paths or a longer alternative.
Use a trusted, unedited report. Its snapshot cannot be authenticated offline.
For large diamonds, use analysis_shortest.py to inspect just one route.
"""

from collections import Counter
from graphlib import TopologicalSorter
import json
import re
import sys


def unique_object(pairs):
    result = dict(pairs)
    if len(result) != len(pairs):
        raise ValueError("duplicate JSON key")
    return result


def text(value):
    if not isinstance(value, str) or not value.strip():
        raise ValueError("expected nonempty text")
    return value


def check_count(value, expected):
    if type(value) is not int or value != expected:
        raise ValueError("inconsistent graph count")


def read_graph(filename, target):
    with open(filename, encoding="utf-8") as stream:
        report = json.load(stream, object_pairs_hook=unique_object)
    if (
        type(report["schema_version"]) is not int or report["schema_version"] != 1
        or report["command"] != "deps" or report["complete"] is not True
        or report["success"] is not True or "error" in report
        or not re.fullmatch(r"[0-9a-f]{64}", report["graph_id"])
        or report["reverse_scope"] != "distinct reaching modules in selected closure"
    ):
        raise ValueError("expected a successful complete v1 deps graph")
    scope = text(report["scope"])
    nodes, edges, modules = report["nodes"], report["edges"], report["modules"]
    if not (isinstance(nodes, dict) and isinstance(edges, dict) and isinstance(modules, list)):
        raise ValueError("missing graph tables")
    if target not in nodes or target == "core":
        raise ValueError("expected an exact versioned node key in this closure")
    if nodes["core"]["path"] != "core" or edges.keys() != nodes.keys() - {"core"}:
        raise ValueError("incomplete edge table")
    for key, direct in edges.items():
        node = nodes[key]
        if key != f'{text(node["path"])}@{text(node["version"])}#{text(node["package"])}':
            raise ValueError("inconsistent module identity")
        if not isinstance(direct, dict) or "core" not in direct or direct.keys() - nodes.keys():
            raise ValueError("missing or unknown dependency")
        if any(kinds not in (["import"], ["import", "re-export"]) for kinds in direct.values()):
            raise ValueError("unknown edge kinds")

    # Dependencies precede consumers. Check the saved closure independently
    # of optional footprints and retain the minimum hop count to the target.
    # Drop each closure after its last consumer unless a selected row needs it.
    uses = Counter(n for direct in edges.values() for n in direct)
    uses.update(row["module"] for row in modules)
    reachable = {"core": set()}
    reverse = Counter()
    distance = {target: 0}
    for source in TopologicalSorter(edges).static_order():
        if source == "core":
            continue
        direct = edges[source]
        reachable[source] = set(direct).union(*(reachable[n] for n in direct))
        reverse.update(reachable[source])
        for n in direct:
            uses[n] -= 1
            if not uses[n]:
                del reachable[n]
        hops = [distance[n] + 1 for n in direct if n in distance]
        if hops:
            distance[source] = min(hops)
    for key, node in nodes.items():
        check_count(node["reverse_count"], reverse[key])

    selected = set()
    for row in modules:
        key = row["module"]
        if key in selected or row["direct"] != edges[key]:
            raise ValueError("duplicate or inconsistent selected module")
        selected.add(key)
        check_count(row["direct_count"], len(edges[key]))
        check_count(row["transitive_count"], len(reachable[key]))
        saved = row["reachable"]
        if (not isinstance(saved, list) or len(saved) != len(reachable[key])
                or set(saved) != reachable[key]):
            raise ValueError("inconsistent reachable modules")
    if not selected or selected.union(*(reachable[n] for n in selected)) != nodes.keys():
        raise ValueError("graph differs from selected closure")
    owner = nodes[next(iter(selected))]["package"]
    if scope == "all" and selected != {n for n in edges if nodes[n]["package"] == owner}:
        raise ValueError("inconsistent owner selection")
    if scope != "all" and len(selected) != 1:
        raise ValueError("expected one selected file")

    # Insertion order puts shortest suffixes before the nodes that use them.
    steps = {}
    for n in distance:
        steps[n] = sorted(
            (dest for dest in edges[n] if distance.get(dest) == distance[n] - 1),
            key=lambda dest: (nodes[dest]["path"], dest),
        )
    return report, selected, distance, steps


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit("usage: analysis_consumers.py REPORT FULL_MODULE_ID")
    target = sys.argv[2]
    try:
        report, selected, distance, steps = read_graph(sys.argv[1], target)
    except (OSError, ValueError, KeyError, TypeError) as error:
        sys.exit(f"unknown reachability: {error}")

    nodes, edges = report["nodes"], report["edges"]
    print(f'graph_id={report["graph_id"]} scope={json.dumps(report["scope"])} complete=true')
    print(report["reverse_scope"], nodes[target]["reverse_count"])
    print("Module edges only. Actual use and consumers outside this closure are unknown.")
    ordered = sorted(distance, key=lambda n: (nodes[n]["path"], n))
    labels = {n: f"[{i}]" for i, n in enumerate(ordered, 1)}
    for n in ordered:
        print(labels[n], "selected" if n in selected else "dependency", json.dumps(n))
    print("Target", labels[target])
    for heading, consumers in (
        ("Direct", [n for n in ordered if distance[n] == 1]),
        ("Indirect", [n for n in ordered if distance[n] > 1]),
    ):
        print(heading, len(consumers))
        for source in consumers:
            stack = [(source, labels[source])]
            while stack:
                node, route = stack.pop()
                if node == target:
                    print(" ", route)
                for n in reversed(steps[node]):
                    kinds = "+".join(edges[node][n])
                    stack.append((n, f"{route} --{kinds}--> {labels[n]}"))
