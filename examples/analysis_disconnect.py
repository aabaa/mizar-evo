r"""Compare explicit edge removals on one trusted saved deps graph (Python 3.9+).

List the catalog first. Copy the graph_id, edge labels and node labels from it.
Each --remove starts a separate plan against the same unchanged graph.

    python3 -B examples/analysis_disconnect.py graph.json
    python3 -B examples/analysis_disconnect.py graph.json "$id" \
        --remove e8 e9 --remove e8 e9 e11 e6 --remove e8 e9 e11 e6 e2 \
        --isolate n6 n5 --protect n3 n4

In #464 the first plan drops both cedar -> quartz kinds (e8 and e9).
Alder still reaches quartz via heath (e3, e11). Brook loses its route.
Follow path labels through edges and nodes to the original report's
edges[full_source][full_target][kind_index] array slot.
Indices start at zero. Each saved kind can survive independently in this
virtual graph. The report collapses repeated source occurrences. A path
identifies graph edges only, never a particular statement or policy witness.

Every selected entry is checked against every node, including implicit core.
Paths take at least one step. Break shortest ties by canonical module path,
full key and kind index. A detour replaces the chosen shortest path,
possibly just its kind. An unchanged path says nothing about other routes.
Isolation requires no entry to reach the target. Protection preserves only
previously reachable pairs. For each [entry, target] in isolation_failed or
protected_lost, follow routes[entry][target].after or .before respectively.
Plan numbers start at one. Equal reachability ignores path differences.
Compare protected losses by strict inclusion among the supplied plans
meeting isolation. No edit, build or policy verdict.
"""

import argparse
from collections import deque
import json
import sys

from analysis_consumers import read_capture


def paths(entries, outgoing, removed):
    routes = {}
    for entry in entries:
        queue = deque([entry])
        while queue:
            source = queue.popleft()
            for edge, target in outgoing.get(source, ()):
                if edge in removed or (entry, target) in routes:
                    continue
                routes[entry, target] = routes.get((entry, source), []) + [edge]
                queue.append(target)
    return routes


def select(labels, catalog):
    chosen = set(labels)
    if len(chosen) != len(labels) or chosen - catalog.keys():
        raise ValueError(f"unknown or repeated selection in {labels}")
    return chosen


def compare(args):
    graph, selected, _, _ = read_capture(args.report, "entries")
    direct = graph["edges"]

    def order(key):
        return graph["nodes"][key]["path"], key

    sources = sorted(direct, key=order)
    labels = {key: f"n{i}" for i, key in enumerate(sources, 1)}
    labels["core"] = "core"
    nodes = {label: key for key, label in labels.items()}
    entries = [labels[key] for key in sources if key in selected]
    edges, outgoing = {}, {}
    for source in sources:
        for target in sorted(direct[source], key=order):
            for index, kind in enumerate(direct[source][target]):
                edge = f"e{len(edges) + 1}"
                edges[edge] = {"source": labels[source], "target": labels[target],
                               "kind": kind, "kind_index": index}
                outgoing.setdefault(labels[source], []).append((edge, labels[target]))

    result = {"graph_id": graph["graph_id"], "scope": graph["scope"],
              "entries": entries, "nodes": nodes, "edges": edges}
    if args.graph_id is None and not (args.remove or args.isolate or args.protect):
        return result
    if args.graph_id != graph["graph_id"] or not args.remove:
        raise ValueError("expected this catalog's graph_id and at least one --remove")
    isolate = select(args.isolate, nodes)
    protect = select(args.protect, nodes)
    before = paths(entries, outgoing, set())
    plans, groups, losses = [], {}, {}
    for number, choices in enumerate(args.remove, 1):
        removed = select(choices, edges)
        after = paths(entries, outgoing, removed)
        groups.setdefault(frozenset(after), []).append(number)
        blocked, lost = [], set()
        rows = {}
        for entry in entries:
            rows[entry] = {}
            for target in nodes:
                pair = entry, target
                old, new = before.get(pair), after.get(pair)
                if old is None:
                    status = "previously_unreachable"
                elif new is None:
                    status = "lost"
                    if target in protect:
                        lost.add(pair)
                else:
                    status = "unchanged_path" if new == old else "detour"
                    if target in isolate:
                        blocked.append(pair)
                rows[entry][target] = {"status": status, "before": old, "after": new}
        if isolate and not blocked:
            losses[number] = lost
        plans.append({"plan": number, "removed": choices, "routes": rows,
                      "isolation_failed": blocked, "protected_lost": sorted(lost)})

    return {
        **result, "isolate": args.isolate, "protect": args.protect, "plans": plans,
        "same_reachability": [group for group in groups.values() if len(group) > 1],
        "fewer_protected_losses": [
            {"fewer": a, "more": b} for a in losses for b in losses if losses[a] < losses[b]
        ],
        "note": "Virtual edges only. No source occurrence, edit safety, build or policy inference.",
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter, allow_abbrev=False
    )
    parser.add_argument("report")
    parser.add_argument("graph_id", nargs="?")
    parser.add_argument("--remove", metavar="EDGE", nargs="+", action="append")
    parser.add_argument("--isolate", metavar="NODE", nargs="+", action="extend", default=[])
    parser.add_argument("--protect", metavar="NODE", nargs="+", action="extend", default=[])
    try:
        print(json.dumps(compare(parser.parse_args()), indent=2))
    except (OSError, ValueError, KeyError, TypeError, RecursionError) as error:
        sys.exit(f"unknown reachability: {error}")
