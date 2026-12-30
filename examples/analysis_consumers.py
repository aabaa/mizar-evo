"""Explore consumers or plan a dependency-first reading with Python 3.9+.

At a locked package root, keep a successful capture and copy a full node
key including its package suffix from the list (keys can contain spaces).

    cargo mizar deps --all --json > graph.json && jq -r '.edges | keys[]' graph.json
    python3 /path/to/examples/analysis_consumers.py --layers graph.json 'path@version#package'

Start with layer 1, then read up to the target. Entries in the same layer
can be read independently once all earlier layers are understood.
Cycles are rejected, so each bracketed number identifies one source module.
The target's layer counts modules on a longest chain, including both ends.
Each chain has one fewer edge. In a diamond both longest chains have 2 edges
and 3 modules. Both counts exclude virtual core and its incoming edges.
Follow starred imports from the target to see every longest choice without
expanding all paths.
The example chain breaks ties by canonical path then full key. If Python
cannot render the exact count as a decimal, the query fails.
Look up the quoted keys in nodes[key], edges[from][to] and, for selected
sources, modules[].module. A re-export shares the import's single edge.

--layers also reads a single complete cargo mizar deps-check --all --json
capture, even on policy failure. Keep the original exit status. This query
doesn't check policy or use optional footprints (null means unavailable).

Without --layers, a deps query shows all shortest routes to the target.

    python3 /path/to/examples/analysis_consumers.py graph.json 'path@version#package'

For a narrower graph, capture with --file src/example.miz instead of --all.
Use a package-relative path. The report omits the package root needed to
check absolute paths offline.
The file selects the root. The query target can be any source in its closure,
including an external dependency. Each consumer appears in just one group,
even when it has several shortest paths or a longer alternative.
Use a trusted, unedited report. Its snapshot cannot be authenticated offline.
Large diamonds can produce exponentially many equally short routes.
"""

from collections import Counter
from graphlib import TopologicalSorter
import json
import posixpath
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


layers = sys.argv[1:2] == ["--layers"]
if len(sys.argv) != (4 if layers else 3):
    sys.exit("usage: analysis_consumers.py [--layers] REPORT FULL_MODULE_ID")
filename, target = sys.argv[-2:]
try:
    with open(filename, encoding="utf-8") as stream:
        report = json.load(stream, object_pairs_hook=unique_object)
    if (
        type(report["schema_version"]) is not int or report["schema_version"] != 1
        or report["complete"] is not True or "error" in report
        or (not layers and (report["command"] != "deps" or report["success"] is not True))
        or not re.fullmatch(r"[0-9a-f]{64}", report["graph_id"])
        or report["reverse_scope"] != "distinct reaching modules in selected closure"
    ):
        raise ValueError("expected a complete v1 dependency graph" if layers
                         else "expected a successful complete v1 deps graph")
    scope = text(report["scope"])
    nodes, edges, modules = report["nodes"], report["edges"], report["modules"]
    if not (isinstance(nodes, dict) and isinstance(edges, dict) and isinstance(modules, list)):
        raise ValueError("missing graph tables")
    if target not in nodes or target == "core":
        raise ValueError("expected an exact versioned node key in this closure")
    if nodes["core"]["path"] != "core" or edges.keys() != nodes.keys() - {"core"}:
        raise ValueError("incomplete edge table")
    if layers:
        command, violations = report["command"], report["violations"]
        if (command not in ("deps", "deps-check") or not isinstance(violations, list)
                or type(report["policy_active"]) is not bool
                or report["success"] is not (violations == [])
                or (violations and (command == "deps" or not report["policy_active"]))):
            raise ValueError("inconsistent dependency report status")
        core = nodes["core"]
        if core["edition"] != "2026" or not re.fullmatch(r"[0-9a-f]{64}", core["interface_digest"]):
            raise ValueError("missing core identity")
    package_versions = {}
    for key, direct in edges.items():
        node = nodes[key]
        if key != f'{text(node["path"])}@{text(node["version"])}#{text(node["package"])}':
            raise ValueError("inconsistent module identity")
        version = node["version"]
        if package_versions.setdefault(node["package"], version) != version:
            raise ValueError("inconsistent versions for the same package ID")
        if not isinstance(direct, dict) or "core" not in direct or direct.keys() - nodes.keys():
            raise ValueError("missing or unknown dependency")
        if any(kinds not in (["import"], ["import", "re-export"]) for kinds in direct.values()):
            raise ValueError("unknown edge kinds")
        if layers:
            aliases = node["core_aliases"]
            if (not re.fullmatch(r"[0-9a-f]{64}", node["source_hash"])
                    or not isinstance(aliases, list) or aliases != sorted(set(map(text, aliases)))):
                raise ValueError("invalid source hash or core aliases")

    # Dependencies precede consumers. Check the saved closure independently
    # of optional footprints and retain the minimum hop count to the target.
    reachable = {"core": set()}
    reverse = Counter()
    distance = {target: 0}
    for source in TopologicalSorter(edges).static_order():
        if source == "core":
            continue
        direct = edges[source]
        reachable[source] = set(direct).union(*(reachable[n] for n in direct))
        reverse.update(reachable[source])
        if layers:
            continue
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
    first = nodes[next(iter(selected))]
    owner = first["package"]
    if scope == "all" and selected != {n for n in edges if nodes[n]["package"] == owner}:
        raise ValueError("inconsistent owner selection")
    if scope != "all":
        if len(selected) != 1:
            raise ValueError("expected one selected file")
        selector = scope.replace("\\", "/")
        if re.match(r"/|[A-Za-z]:", selector):
            raise ValueError("unsupported file scope: expected a package-relative path")
        parts = first["path"].split(".")
        if len(parts) < 2 or not all(re.fullmatch(r"[A-Za-z_][A-Za-z0-9_']*", p) for p in parts):
            raise ValueError("unsupported selected module path")
        if posixpath.normpath(selector) != "src/" + "/".join(parts[1:]) + ".miz":
            raise ValueError("file scope does not match the selected module")
    if layers:
        for row in violations:
            start, end, path = row["source"], row["target"], row["witness"]
            if start not in selected:
                raise ValueError("unselected violation source")
            if text(row["rule"]).startswith("limit "):
                if end is not None or path is not None:
                    raise ValueError("unexpected route for a limit")
                continue
            if (not isinstance(path, list) or len(path) < 2 or path[0] != start
                    or path[-1] != end or any(b not in edges[a] for a, b in zip(path, path[1:]))):
                raise ValueError("inconsistent saved witness")

        # A successful topological pass proves every SCC is a singleton
        # (§12.3.4 rejects cycles). Its order also orders the condensation.
        closure = reachable[target] | {target}
        depth = {"core": 0}
        count = {"core": 1}
        best = {}
        for n in reachable:
            if n == "core" or n not in closure:
                continue
            level = max(depth[d] for d in edges[n])
            depth[n] = level + 1
            best[n] = sorted((d for d in edges[n] if depth[d] == level),
                             key=lambda d: (nodes[d]["path"], d))
            count[n] = sum(count[d] for d in best[n])

        # A local tie matters only if a longest chain from the target reaches it.
        longest = {target}
        for n in reversed(best):
            if n in longest:
                longest.update(best[n])
        chain = [target]
        while depth[chain[-1]] > 1:
            chain.append(best[chain[-1]][0])
        total = str(count[target])
except (OSError, ValueError, KeyError, TypeError) as error:
    sys.exit(f"unknown reachability: {error}")

print(f'graph_id={report["graph_id"]} scope={json.dumps(scope)} complete=true')
if layers:
    ordered = sorted(best, key=lambda n: (depth[n], nodes[n]["path"], n))
    labels = {n: f"[{i}]" for i, n in enumerate(ordered, 1)}
    labels["core"] = "core"
    print(command, f'policy_active={report["policy_active"]} success={report["success"]}')
    print("Target", labels[target], json.dumps(target))
    print("Reading guide only. No build-order guarantee. Proof use unknown.")
    print("No cycles. Each source is one strongly connected component. Implicit core is separate.")
    print("core", core["edition"], core["interface_digest"])
    print(f"Longest chains: {total} | Length in edges: {depth[target] - 1} | "
          f"Source modules per chain: {depth[target]}")
    print("One longest chain, dependency first:", " then ".join(labels[n] for n in reversed(chain)))
    print("Edges point to dependencies. * marks every longest-chain choice.")
    previous = 0
    for n in ordered:
        if depth[n] != previous:
            previous = depth[n]
            print("Layer 1 independent entries" if previous == 1 else f"Layer {previous}")
        print(labels[n], "selected" if n in selected else "dependency", json.dumps(n))
        for d in sorted(edges[n], key=lambda d: (nodes[d]["path"], d)):
            star = "*" if n in longest and d != "core" and depth[n] == depth[d] + 1 else " "
            kinds = "+".join(edges[n][d])
            if d == "core":
                kinds += " aliases=" + json.dumps(nodes[n]["core_aliases"])
            print(" ", star, "->", labels[d], kinds)
    sys.exit(0)
print(report["reverse_scope"], reverse[target])
print("Module edges only. Actual use and consumers outside this closure are unknown.")
ordered = sorted(distance, key=lambda n: (nodes[n]["path"], n))
labels = {n: f"[{i}]" for i, n in enumerate(ordered, 1)}
steps = {}
for n in ordered:
    print(labels[n], "selected" if n in selected else "dependency", json.dumps(n))
    # Keep every edge that reduces the remaining distance by one.
    steps[n] = sorted(
        (dest for dest in edges[n] if distance.get(dest) == distance[n] - 1),
        key=lambda dest: (nodes[dest]["path"], dest),
    )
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
