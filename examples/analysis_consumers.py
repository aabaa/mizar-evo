"""Query a saved import graph with Python 3.9+.

At a locked package root, keep a successful capture and copy a full node
key including its package suffix from the list (keys can contain spaces).

    cargo mizar deps --all --json > graph.json && jq -r '.edges | keys[]' graph.json
    python3 /path/to/examples/analysis_consumers.py graph.json 'path@version#package'
    python3 /path/to/examples/analysis_consumers.py --layers graph.json 'path@version#package'
    python3 /path/to/examples/analysis_consumers.py --entries graph.json "$id1" "$id2" "$id3"
    python3 /path/to/examples/analysis_consumers.py --common graph.json "$entry1" "$entry2"
    python3 /path/to/examples/analysis_consumers.py --sources graph.json "$target1" "$target2"
    python3 /path/to/examples/analysis_consumers.py --direct-starts graph.json "$source"
    python3 /path/to/examples/analysis_consumers.py --reexport-routes graph.json "$source" "$target"

For a narrower graph, capture with --file src/example.miz instead of --all.
Use a package-relative path for all queries. The report omits the package
root needed to check absolute or drive-prefixed paths offline.
The file selects the root. Targets and entries can be any sources in its
closure, including external dependencies.

The one-key query shows all shortest routes to the target. Each consumer
appears in just one group. Large diamonds can produce exponentially many
equally short routes.
Use a trusted, unedited report. Its snapshot cannot be authenticated offline.

With --layers, start at layer 1 and read up to the target. Modules in the
same layer can be read independently once all earlier layers are understood.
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

With --entries, supply two or more distinct non-core keys from one graph.
Use --all or a canonical src/dir/file.miz selector. The JSON partitions
dependencies by which entries reach them via one or more edges. An entry
can itself be another's dependency. The edges table maps each source to
its direct targets and kinds. The core table lists edges to implicit core
by source. Footprints describe each module's own imports, with null for
unavailable metrics or an entire missing selection row. Interfaces can
overlap, so there is no sum. Reachability alone cannot show theorem use.

For --common and --sources give at least two distinct ordinary keys.
--common requires selected entries and includes each entry in its own
closure. Start at the common modules no other common module reaches.
Each route is one example. Other routes can bypass a reading start.
--sources accepts targets anywhere in the closure. It starts with the
most downstream selected users reaching every target by nonempty paths.
Follow each route backwards to an upstream selected user. A user can
appear under several starts. Routes may cross unselected dependencies.

With --direct-starts, choose one selected source. Its inclusion-minimal
reading starts cover all ordinary dependencies, counting each start itself.
Each other direct dependency has one example route from a start. This
doesn't establish import necessity or removability, visibility, actual use,
proof dependencies or policy compliance.

With --reexport-routes, choose a selected source and any ordinary target.
Compare a shortest nonempty route with routes requiring a re-export marker
on every edge after the first. A direct import qualifies in one step.
Each qualifying first dependency gets one shortest example, shortest first,
breaking ties by module path then full key. A combined import and re-export
counts as one edge. Markers alone cannot establish declaration propagation,
actual use, safe import removal or policy compliance.

To find shared policy witnesses, save both reports from the same unchanged
package with the same selector. Keep the exit codes. A complete check with
violations exits 1. The reader's exit code covers the query only.

    cargo mizar deps --all --json > graph.json
    cargo mizar deps-check --all --json > policy.json
    python3 /path/to/examples/analysis_consumers.py graph.json --policy policy.json

Each edge lists distinct saved paths by witness ID. Its entry_witnesses
are the subset that start with that edge. Multiple rules can cite the same
path. Limits have no path. Null footprint values mean UNKNOWN. Only a
fresh check can assess an edit. The captures cannot establish policy identity.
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


def read_report(filename):
    with open(filename, encoding="utf-8") as stream:
        return json.load(stream, object_pairs_hook=unique_object, parse_constant=int)


def read_capture(filename, mode, keys=()):
    report = read_report(filename)
    command = report["command"]
    if (
        type(report["schema_version"]) is not int or report["schema_version"] != 1
        or report["complete"] is not True or "error" in report
        or (command != "deps" and not (mode == "layers" and command == "deps-check"))
        or (command == "deps" and report["success"] is not True)
        or not re.fullmatch(r"[0-9a-f]{64}", report["graph_id"])
        or report["reverse_scope"] != "distinct reaching modules in selected closure"
    ):
        raise ValueError("expected a complete v1 dependency graph" if mode == "layers"
                         else "expected a successful complete v1 deps graph")
    scope = text(report["scope"])
    nodes, edges, modules = report["nodes"], report["edges"], report["modules"]
    if not (isinstance(nodes, dict) and isinstance(edges, dict) and isinstance(modules, list)):
        raise ValueError("missing graph tables")
    if any(n not in nodes or n == "core" for n in keys):
        raise ValueError("expected an exact versioned node key in this closure")
    if len(set(keys)) != len(keys):
        raise ValueError("duplicate entry")
    core = nodes["core"]
    if core["path"] != "core" or edges.keys() != nodes.keys() - {"core"}:
        raise ValueError("incomplete edge table")
    if mode != "consumers":
        violations = report["violations"]
        if (not isinstance(violations, list) or type(report["policy_active"]) is not bool
                or report["success"] is not (violations == [])
                or (violations and not report["policy_active"])):
            raise ValueError("inconsistent dependency report status")
        if core["edition"] != "2026" or not re.fullmatch(r"[0-9a-f]{64}", core["interface_digest"]):
            raise ValueError("missing core identity")
    if mode == "policy" and (
        report["units"]["counts"] != "distinct identities"
        or report["units"]["null"] != "unavailable"
    ):
        raise ValueError("inconsistent deps metadata")
    if mode == "entries":
        if "package" in core or "version" in core:
            raise ValueError("unsupported core identity")
        number = r"(?:0|[1-9][0-9]*)"
        pre = rf"(?:{number}|[0-9]*[a-zA-Z-][a-zA-Z0-9-]*)"
        semver = (rf"({number})\.({number})\.({number})(?:-{pre}(?:\.{pre})*)?"
                  r"(?:\+[a-zA-Z0-9-]+(?:\.[a-zA-Z0-9-]+)*)?")
    # Cargo IDs are opaque, even when they contain '#' and '@'.
    packages = {}
    for key, direct in edges.items():
        node = nodes[key]
        if key != f'{text(node["path"])}@{text(node["version"])}#{text(node["package"])}':
            raise ValueError("inconsistent module identity")
        parts = node["path"].split(".")
        identity = parts[0], node["version"]
        if (len(parts) < 2 or not all(re.fullmatch(r"[A-Za-z_][A-Za-z_0-9']*", p) for p in parts)
                or packages.setdefault(node["package"], identity) != identity):
            raise ValueError("inconsistent package name, version or module path")
        if mode != "consumers" and not re.fullmatch(r"[0-9a-f]{64}", node["source_hash"]):
            raise ValueError("invalid source hash")
        if mode in ("layers", "policy"):
            aliases = node["core_aliases"]
            if not isinstance(aliases, list) or aliases != sorted({text(a) for a in aliases}):
                raise ValueError("invalid core aliases")
        if mode == "entries":
            root, version, package = parts[0], node["version"], node["package"]
            match = re.fullmatch(semver, version)
            if not match or any(int(v) >= 2**64 for v in match.groups()):
                raise ValueError("unsupported package version")
            if (root == "core" or not re.fullmatch(r"[a-z][a-z0-9]*(?:_[a-z0-9]+)*", root)
                    or not package.isprintable() or package != package.strip()):
                raise ValueError("unsupported module identity")
        if not isinstance(direct, dict) or "core" not in direct or direct.keys() - nodes.keys():
            raise ValueError("missing or unknown dependency")
        if any(kinds not in (["import"], ["import", "re-export"]) for kinds in direct.values()):
            raise ValueError("unknown edge kinds")

    # Dependencies precede consumers. Check the closure independently of footprints.
    # Retain selected rows and any queried closures through their last use.
    uses = Counter(n for direct in edges.values() for n in direct)
    uses.update(row["module"] for row in modules)
    retained = keys if mode in ("layers", "entries") else ()
    uses.update(retained)
    reachable = {"core": set()}
    reverse = Counter()
    order = list(TopologicalSorter(edges).static_order())
    for source in order:
        if source == "core":
            continue
        direct = edges[source]
        reachable[source] = set(direct).union(*(reachable[n] for n in direct))
        reverse.update(reachable[source])
        for n in direct:
            uses[n] -= 1
            if not uses[n]:
                del reachable[n]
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
        path = first["path"].partition(".")[2].replace(".", "/")
        expected = f"src/{path}.miz"
        if posixpath.normpath(selector) != expected or (mode == "entries" and scope != expected):
            raise ValueError("file scope does not match the selected module")
    return report, selected, order, {n: reachable[n] for n in retained}


def read_graph(filename, target):
    report, selected, order, _ = read_capture(filename, "consumers", [target])
    return report, selected, *shortest_steps(report, order, target)


def shortest_steps(report, order, target):
    nodes, edges = report["nodes"], report["edges"]
    distance = {target: 0}
    for source in order:
        direct = edges.get(source, {})
        hops = [distance[n] + 1 for n in direct if n in distance]
        if hops:
            distance[source] = min(hops)

    # Insertion order puts shortest suffixes before the nodes that use them.
    steps = {}
    for n in distance:
        steps[n] = sorted(
            (dest for dest in edges.get(n, {}) if distance.get(dest) == distance[n] - 1),
            key=lambda dest: (nodes[dest]["path"], dest),
        )
    return distance, steps


def show_layers(filename, target):
    report, selected, order, reachable = read_capture(filename, "layers", [target])
    nodes, edges = report["nodes"], report["edges"]
    core, command = nodes["core"], report["command"]
    for row in report["violations"]:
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
    for n in order:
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

    print(f'graph_id={report["graph_id"]} scope={json.dumps(report["scope"])} complete=true')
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


def show_frontier(filename, keys, reverse):
    report, selected, order, reachable = read_capture(filename, "entries", keys)
    edges, nodes = report["edges"], report["nodes"]
    requested = set(keys)
    if reverse:
        # The validated rows include paths through unselected dependencies.
        rows = {row["module"]: row["reachable"] for row in report["modules"]}
        sources = {n for n in selected if requested.issubset(rows[n])}
        starts = {n for n in sources if sources.isdisjoint(rows[n])}
    else:
        if not requested <= selected:
            raise ValueError("expected selected entries")
        sources = requested
        common = reachable[keys[0]] | {keys[0]}
        for n in keys[1:]:
            common.intersection_update(reachable[n] | {n})
        common.remove("core")
        # Every intermediate below a common module is common too, so a
        # direct incoming edge suffices to exclude a downstream module.
        starts = common.difference(*(edges[n] for n in common))
        covered = starts.copy()
        for n in reversed(order):
            if n in covered:
                covered.update(edges[n].keys() - {"core"})
        if covered != common:
            raise ValueError("reading starts do not cover the common modules")

    def ordered(group):
        return sorted(group, key=lambda n: (nodes[n]["path"], n))

    print(f'graph_id={report["graph_id"]} scope={json.dumps(report["scope"])} complete=true')
    for n in ordered(requested):
        print("Target" if reverse else "Entry (self included)", json.dumps(n))
    if reverse:
        print("Downstream selected users reaching all targets by nonempty paths:", len(starts))
    else:
        print("Common ordinary modules (starts and their dependencies):", len(common))
        for n in ordered(common):
            print(" ", json.dumps(n))
        print("Implicit core is separate." if common else "Only implicit core is shared.")
    for start in ordered(starts):
        print("Reading start", json.dumps(start))
        if reverse and len(starts) == len(sources):
            continue
        distance, steps = shortest_steps(report, order, start)
        upstream = (sources & distance.keys()) - {start} if reverse else sources
        for n in ordered(upstream):
            route = [json.dumps(n)]
            while n != start:
                dest = steps[n][0]
                route.extend((f"--{'+'.join(edges[n][dest])}-->", json.dumps(dest)))
                n = dest
            print("  Example path", " ".join(route))


def show_direct_starts(filename, source):
    report, selected, _, reachable = read_capture(filename, "entries", [source])
    if source not in selected:
        raise ValueError("expected a selected source")
    nodes, edges = report["nodes"], report["edges"]
    ordinary = sorted(reachable[source] - {"core"}, key=lambda n: (nodes[n]["path"], n))
    direct = [n for n in ordinary if n in edges[source]]

    # In this DAG, following predecessors inside the closure must end at a
    # direct dependency. No other dependency can reach such a starting point.
    predecessor = {}
    for n in ordinary:
        for dest in edges[n]:
            if dest != "core":
                predecessor.setdefault(dest, n)
    starts = [n for n in direct if n not in predecessor]

    print(f'graph_id={report["graph_id"]} scope={json.dumps(report["scope"])} complete=true')
    print("Selected source", json.dumps(source))
    print("Ordinary dependencies covered (excluding implicit core):", len(ordinary))
    print("Inclusion-minimal reading starts:", len(starts))
    for n in starts:
        print("  Start", json.dumps(n), "+".join(edges[source][n]))
    print("Other direct dependencies reachable from these starts:", len(direct) - len(starts))
    for n in direct:
        if n in predecessor:
            print("  Direct", json.dumps(n), "+".join(edges[source][n]))
            route = [json.dumps(n)]
            while n in predecessor:
                prev = predecessor[n]
                route.extend((f"--{'+'.join(edges[prev][n])}-->", json.dumps(prev)))
                n = prev
            print("    Example path", " ".join(reversed(route)))
    print("Reachability only. Import necessity, removal safety, visibility, use,"
          " proof dependencies and policy compliance are unknown.")


def show_reexport_routes(filename, source, target):
    report, selected, order, _ = read_capture(filename, "entries", {source, target})
    if source not in selected:
        raise ValueError("expected a selected source")
    nodes, edges = report["nodes"], report["edges"]
    distance, steps = shortest_steps(report, order, target)
    print(f'graph_id={report["graph_id"]} scope={json.dumps(report["scope"])} complete=true')
    print("Selected source", json.dumps(source))
    print("Target", json.dumps(target))
    if not distance.get(source):
        print("No nonempty ordinary route and no qualifying route.")
        return

    # Restrict only the suffix. Its distance from the target itself is zero.
    marked = {
        n: {d: kinds for d, kinds in direct.items() if "re-export" in kinds}
        for n, direct in edges.items()
    }
    suffix, next_steps = shortest_steps({**report, "edges": marked}, order, target)
    firsts = sorted(
        edges[source].keys() & suffix.keys(), key=lambda n: (suffix[n], nodes[n]["path"], n)
    )
    routes = [("Shortest ordinary route", steps[source][0], steps)]
    for first in firsts:
        label = ("Direct import (1 edge)" if first == target
                 else f"Via re-export ({suffix[first] + 1} edges)")
        routes.append((label, first, next_steps))
    for label, first, choices in routes:
        route = [json.dumps(source)]
        n, dest = source, first
        while True:
            route.extend((f"--{'+'.join(edges[n][dest])}-->", json.dumps(dest)))
            if dest == target:
                break
            n, dest = dest, choices[dest][0]
        print(label, " ".join(route))
    if not firsts:
        print("Ordinary routes exist, but none has a re-export on every edge after the first.")


def show_entries(filename, entries):
    report, _, _, reachable = read_capture(filename, "entries", entries)
    modules, edges = report["modules"], report["edges"]
    if report["units"] != {
        "counts": "distinct identities",
        "interface_bytes": "canonical ModuleSummary JSON and authenticated TG record bytes",
        "null": "unavailable",
    }:
        raise ValueError("unsupported footprint units")
    footprints = {}
    for row in modules:
        footprint = row["footprint"]
        if footprint["complete"] is not False:
            raise ValueError("unsupported footprint completeness")
        metrics = {k: footprint[k] for k in ("visible_theorems", "interface_bytes")}
        for value in metrics.values():
            if value is not None and (type(value) is not int or not 0 <= value < 2**64):
                raise ValueError("expected an unsigned count or null")
        footprints[row["module"]] = {"complete": footprint["complete"], **metrics}

    entries.sort()
    unique = {n: [] for n in entries}
    whole_common, part_shared = [], {}
    reached_by = {}
    for entry in entries:
        for key in reachable[entry] - {"core"}:
            reached_by.setdefault(key, []).append(entry)
    for key, sources in sorted(reached_by.items()):
        if len(sources) == 1:
            unique[sources[0]].append(key)
        elif len(sources) == len(entries):
            whole_common.append(key)
        else:
            part_shared[key] = sources

    units = reached_by.keys() | set(entries)
    print(json.dumps({
        "graph_id": report["graph_id"], "scope": report["scope"], "entries": entries,
        "unique": unique, "whole_common": whole_common, "part_shared": part_shared,
        "edges": {n: {t: kinds for t, kinds in edges[n].items() if t != "core"} for n in units},
        "core": {n: edges[n]["core"] for n in units},
        "units": report["units"],
        "footprints": {n: footprints.get(n) for n in units},
    }, sort_keys=True, indent=2))


def policy_index(filename, check):
    graph, selected, order, _ = read_capture(filename, "policy")
    policy = read_report(check)
    rows = policy["violations"]

    # Adapt #434's paired_graph to the same strict JSON reader as the graph.
    # Serialize to distinguish false from 0 and true from 1 in nested objects.
    def shared(report):
        fields = {k: v for k, v in report.items() if k not in ("command", "success", "violations")}
        return json.dumps(fields, sort_keys=True, allow_nan=False)

    if (policy["command"] != "deps-check" or not isinstance(rows, list)
            or policy["success"] is not (rows == []) or (rows and not graph["policy_active"])
            or shared(graph) != shared(policy)):
        raise ValueError("expected matching complete deps and deps-check captures")

    nodes, edges = graph["nodes"], graph["edges"]
    modules = {row["module"]: row for row in graph["modules"]}
    limits = []
    paths = {}
    for row in rows:
        src, dst = text(row["source"]), row["target"]
        rule, path = text(row["rule"]), row["witness"]
        if src not in selected:
            raise ValueError("unselected violation source")
        if rule.startswith("limit ") and dst is None and path is None:
            limit = re.fullmatch(r"limit \S+ max_(direct|transitive)_modules: (\d+) > (\d+)", rule)
            if (not limit or int(limit[2]) != modules[src][limit[1] + "_count"]
                    or int(limit[2]) <= int(limit[3])):
                raise ValueError("inconsistent count limit")
            limits.append(row)
        elif (rule.startswith(("deny ", "allow union ")) and text(dst) in nodes
              and isinstance(path, list) and len(path) >= 2 and path[0] == src and path[-1] == dst):
            paths.setdefault(tuple(path), []).append(rule)
        else:
            raise ValueError("inconsistent violation rule, target or witness")

    def canonical(path):
        return tuple((nodes[n]["path"], n) for n in path)

    # A saved witness must take the first canonical shortest step at every
    # fork. Check paths by target so only one shortest-step table is live.
    by_target = {}
    for path in paths:
        by_target.setdefault(path[-1], []).append(path)
    for dst, group in by_target.items():
        _, steps = shortest_steps(graph, order, dst)
        for path in group:
            if any(steps.get(a, [])[:1] != [b] for a, b in zip(path, path[1:])):
                raise ValueError("inconsistent saved witness")

    witnesses = []
    inverse = {}
    for number, path in enumerate(sorted(paths, key=canonical), 1):
        witnesses.append({"id": number, "path": path, "rules": sorted(paths[path])})
        for hop, (a, b) in enumerate(zip(path, path[1:])):
            edge = inverse.setdefault((a, b), {
                "source": a, "target": b, "kinds": edges[a][b], "implicit_core": b == "core",
                "witnesses": [], "entry_witnesses": [], "violations": 0,
            })
            edge["witnesses"].append(number)
            edge["distinct_witnesses"] = len(edge["witnesses"])
            edge["violations"] += len(paths[path])
            if hop == 0:
                edge["entry_witnesses"].append(number)
    return {
        "graph_id": graph["graph_id"], "scope": graph["scope"],
        "policy_active": graph["policy_active"], "success": policy["success"],
        "violations": len(rows), "distinct_witnesses": len(paths),
        "witnesses": witnesses, "edges": [inverse[e] for e in sorted(inverse, key=canonical)],
        "count_only": sorted(limits, key=lambda r: (canonical([r["source"]]), r["rule"])),
        "footprints": {n: modules[n].get("footprint") for n in sorted(selected)},
        "note": "Saved paths only. Effects of edits and unavailable (null) metrics are UNKNOWN.",
    }


if __name__ == "__main__":
    try:
        args = sys.argv[1:]
        if args and args[0] == "--direct-starts":
            if len(args) != 3:
                sys.exit("usage: analysis_consumers.py --direct-starts REPORT SOURCE")
            show_direct_starts(args[1], args[2])
            sys.exit(0)
        if args and args[0] == "--reexport-routes":
            if len(args) != 4:
                sys.exit("usage: analysis_consumers.py --reexport-routes REPORT SOURCE TARGET")
            show_reexport_routes(args[1], args[2], args[3])
            sys.exit(0)
        if len(args) == 3 and args[0] == "--layers":
            show_layers(args[1], args[2])
            sys.exit(0)
        if args and args[0] in ("--common", "--sources"):
            if len(args) < 4:
                sys.exit(f"usage: analysis_consumers.py {args[0]} REPORT ID ID [ID ...]")
            show_frontier(args[1], args[2:], args[0] == "--sources")
            sys.exit(0)
        if len(args) >= 4 and args[0] == "--entries":
            show_entries(args[1], args[2:])
            sys.exit(0)
        if len(args) == 3 and args[1] == "--policy":
            print(json.dumps(policy_index(args[0], args[2]), indent=2, allow_nan=False))
            sys.exit(0)
        if len(args) != 2 or args[0] in ("--layers", "--entries"):
            sys.exit("usage: analysis_consumers.py [--layers] REPORT ID | "
                     "--entries REPORT ID ID [ID ...] | REPORT --policy CHECK")
        filename, target = args
        report, selected, distance, steps = read_graph(filename, target)
    except (OSError, ValueError, KeyError, TypeError, RecursionError) as error:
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
