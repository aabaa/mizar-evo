"""Query a saved import graph with Python 3.9+.

At a locked package root, keep a successful capture and copy a full node
key including its package suffix from the list (keys can contain spaces).

    cargo mizar deps --all --json > graph.json && jq -r '.edges | keys[]' graph.json
    python3 /path/to/examples/analysis_consumers.py graph.json 'path@version#package'
    python3 /path/to/examples/analysis_consumers.py --layers graph.json 'path@version#package'
    python3 /path/to/examples/analysis_consumers.py --entries graph.json "$id1" "$id2" "$id3"

For a narrower graph, capture with --file src/example.miz instead of --all.
Use a package-relative path for all queries. The report omits the package
root needed to check absolute or drive-prefixed paths offline.
The file selects the root. Targets and entries can be any sources in its
closure, including external dependencies.

The one-key query shows all shortest routes to the target. Each consumer
appears in just one group. Large diamonds can produce exponentially many
equally short routes.
Use a trusted, unedited report. Its snapshot cannot be authenticated offline.

To pick one shortest route without listing them all, supply distinct full
non-core keys from one complete deps or deps-check report and a 1-based rank.

    python3 examples/analysis_consumers.py --shortest-routes graph.json "$root" "$target" 2

The choices table covers every shortest route, including unchosen branches.
For each non-core next edge, "remaining" counts the shortest completions
after that step from a fixed prefix. A zero means the step leaves the
shortest routes. Rank follows module path then full key order at each fork.
Import plus re-export counts once. Counts and rank are decimal strings.
An unreachable target or a rank outside 1 through shortest_count fails.

To split the same shortest routes at a third distinct non-core key, use

    python3 examples/analysis_consumers.py --shortest-via graph.json "$root" "$target" "$via"

via_count and avoiding_count each have a representative path in the same
order as above, or null for zero. Both use the original shortest distance.
via_reachable includes routes of any length through the module.
longer_via_reachable checks for one strictly longer than that distance.

To partition the original shortest routes by two intermediate modules, use
four distinct full non-core keys from a single complete graph.

    python3 examples/analysis_consumers.py --shortest-waypoints graph.json "$root" "$target" "$first" "$second"

The classes both (either order), first_only, second_only and neither sum
to shortest_count. Each has a decimal count and the first canonical path
as a sequence of saved edges, or null when empty. longer_reachable tells
whether any strictly longer route has that same waypoint combination.

To express preferences among the original shortest routes, use

    python3 examples/analysis_consumers.py --shortest-preferred graph.json "$root" "$target" --through "$a" "$b" --avoid "$c"

Either list can be omitted. All keys, including the endpoints, must be
distinct full non-core keys. Minimize visits to avoided modules first,
then maximize visits to desired modules. optimal_count counts all ties.
The first canonical optimum supplies the saved edges, missed_through and
violated_avoid. A missed module may be present on another optimum.

Add --points to compare all tied optima at each intermediate module.

    python3 examples/analysis_consumers.py --shortest-preferred graph.json "$root" "$target" --points --through "$heath" "$cedar"
    python3 examples/analysis_consumers.py --shortest-preferred graph.json "$root" "$target" --points --avoid "$cedar"

For each intermediate key on an original shortest route, points gives the
decimal count of optimal routes through it (possibly zero). A point is
mandatory only if the count equals optimal_count. In the diamond, heath
lies on one of two tied optima. Avoiding cedar makes heath mandatory on
the sole optimum. This says nothing about longer routes or whether a
module can be removed.

Add --removals to drop each --through or --avoid condition in turn.

    python3 examples/analysis_consumers.py --shortest-preferred graph.json "$root" "$target" --through "$cedar" "$heath" --removals

Each removals entry is keyed by the omitted module. It gives the new
optimal_count and canonical path, whether that path changed, and which
intermediate modules became or ceased to be mandatory.
shared_optimal_count counts routes optimal both before and after that
single omission on the same shortest DAG. Dropping the cedar preference
breaks the tie in favor of heath. One route remains optimal and heath
becomes mandatory.

Use --other-through or --other-avoid to compare a second preference setting.

    python3 examples/analysis_consumers.py --shortest-preferred graph.json "$root" "$target" --through "$cedar" --other-through "$heath"

Keys may recur across settings. At least one of the two preference sets
must differ. The comparison object gives the second optimum and counts all
routes optimal for both settings. shared_path is the first canonical such
route, or null. If none exists, divergence follows the first common
optimal step at each fork until the two sets of optimal next keys are
disjoint. In the diamond the prefix has no edges and the choices at alder
are cedar versus heath. --points and --removals still apply to the first
setting.

Add --pareto to see the trade-offs when there is no shared optimum.

    python3 examples/analysis_consumers.py --shortest-preferred graph.json "$root" "$target" --through "$cedar" --other-through "$heath" --pareto

For incompatible settings, comparison.pareto groups shortest routes by
their first and second scores. Each setting minimizes avoid_violations
before maximizing desired_hits. A group drops out if another is at least
as good for both settings and better for one. Groups appear in order of
first-setting preference, each with its decimal count and first canonical
path. Relative to each setting's own optimum, extra_violations counts
additional violations and lost_hits counts forgone hits (negative for hits
gained at the cost of more violations). In the diamond, taking cedar loses
one heath hit and taking heath loses one cedar hit.

Repeat --loss V H OTHER_V OTHER_H to compare inclusive loss limits.

    python3 examples/analysis_consumers.py --shortest-preferred graph.json "$root" "$target" --through "$cedar" --other-through "$heath" --loss 0 0 0 0 --loss 0 1 0 0 --loss 0 1 0 1

Each pair caps extra violations and lost hits relative to that setting's
own optimum. All four limits must be nonnegative integers. In request
order, comparison.bounded gives the limits, decimal count of all
qualifying shortest routes (including dominated ones), and first canonical
path or null. In this example zero loss admits neither route, allowing the
first setting to lose one hit admits heath, and relaxing both admits both
routes with cedar first.

Add --relax-one to try increasing each limit independently. Each bounded
row gains four relaxations in --loss order. Each gives the smallest
positive increase that admits new shortest routes, their decimal count and
their first canonical path. Ties keep all newly admitted routes. If no
increase can help, increase and path are null and count is "0". For
example, if each setting also avoids the other's wish, --loss 1 0 0 1
admits neither route. Allowing one more lost hit for the first setting
recovers heath. Allowing one more violation for the second recovers cedar.

Add --relax-pareto to allow several limits to increase together. Each
bounded row gains minimal_relaxations in lexicographic order. Each option
gives four increases in --loss order, the decimal count of all shortest
routes within the raised limits and their first canonical path. An option
is minimal if reducing any positive increase would leave no route. If any
routes already fit, the only option is four zeros. With the same cross
preferences and --loss 0 0 0 0, no single change works. Increasing by 0 0
1 1 recovers cedar and 1 1 0 0 recovers heath.

Add --relax-for-two to retain at least two shortest routes. Each bounded
row gains two_path_relaxations in lexicographic order. Each option gives
componentwise minimal increases, the decimal count of all routes that fit
and the first two canonical paths. The edge sequences must differ but may
share edges. The list is empty if only one shortest route exists. If two
already fit, the only option is four zeros. With the cross preferences
above, raising 0 0 0 0 by 1 1 1 1 admits both cedar and heath.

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

To compare two independently saved complete deps or deps-check reports,
copy distinct full non-core keys for the root and target from both graphs.

    python3 examples/analysis_consumers.py --compare-reachability before.json after.json "$root" "$target"

The scope and selected module keys must match. A missing endpoint makes
the comparison unknown. For each reachable side, follow one shortest path
of saved edges, breaking ties by module path then full key. For example,
in the narrow-import lesson's two --all graphs, course.intro reaches
reader.sets via reader.collection only before the edit. Both graphs still
contain reader.sets. The comparison says nothing about actual use, policy,
the cause of a change or whether an import can be removed safely.

With --entries, supply two or more distinct non-core keys from one graph.
Use --all or a canonical src/dir/file.miz selector. The JSON partitions
dependencies by which entries reach them via one or more edges. An entry
can itself be another's dependency. The edges table maps each source to
its direct targets and kinds. The core table lists edges to implicit core
by source. Footprints describe each module's own imports, with null for
unavailable metrics or an entire missing selection row. Interfaces can
overlap, so there is no sum. Reachability alone cannot show theorem use.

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
from itertools import combinations
import argparse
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


def shortest_routes(filename, root, target, rank):
    report, _, order, _ = read_layer_graph(filename, [root, target])
    distance, steps = shortest_steps(report, order, target)
    if root not in distance:
        raise ValueError("target unreachable from root")
    if not re.fullmatch(r"[1-9][0-9]*", rank):
        raise ValueError("expected a positive decimal route rank")
    k = int(rank)

    # Restrict suffix counts to the root's shortest routes, including unchosen branches.
    active = {root}
    for source in reversed(steps):
        if source in active:
            active.update(steps[source])
    counts = {target: 1}
    for source, children in steps.items():
        if source in active and source != target:
            counts[source] = sum(counts[n] for n in children)
    if k > counts[root]:
        raise ValueError("rank exceeds shortest route count")

    nodes, edges = report["nodes"], report["edges"]
    choices = {}
    for source in active - {target}:
        onward = set(steps[source])
        choices[source] = [
            {"to": n, "kinds": edges[source][n], "remaining": str(counts[n] if n in onward else 0)}
            for n in sorted(edges[source].keys() - {"core"}, key=lambda n: (nodes[n]["path"], n))
        ]

    # Each next key starts a contiguous block of counts[key] suffixes.
    path = [root]
    while path[-1] != target:
        for n in steps[path[-1]]:
            if k <= counts[n]:
                path.append(n)
                break
            k -= counts[n]
    return {
        "graph_id": report["graph_id"], "scope": report["scope"], "root": root,
        "target": target, "distance": distance[root], "shortest_count": str(counts[root]),
        "choices": choices, "rank": rank, "path": path,
    }


def shortest_via(filename, root, target, via):
    report, _, order, reachable = read_layer_graph(filename, [root, target, via])
    distance, steps = shortest_steps(report, order, target)
    if root not in distance:
        raise ValueError("target unreachable from root")

    # Each shortest prefix at via can pair with every shortest suffix there.
    prefixes = Counter({root: 1})
    for source in reversed(steps):
        if source in prefixes:
            for child in steps[source]:
                prefixes[child] += prefixes[source]
    suffixes = {target: 1}
    avoiding = {target: 1}
    for source, children in steps.items():
        if source in prefixes and source != target:
            suffixes[source] = sum(suffixes[n] for n in children)
            avoiding[source] = 0 if source == via else sum(avoiding[n] for n in children)
    via_count = prefixes[via] * suffixes.get(via, 0)

    # Take the first canonical step with a completion in the requested class.
    via_path = [root] if via_count else None
    if via_path:
        while via_path[-1] != via:
            via_path.append(next(n for n in steps[via_path[-1]] if suffixes[n] > avoiding[n]))
        while via_path[-1] != target:
            via_path.append(steps[via_path[-1]][0])
    avoiding_path = [root] if avoiding[root] else None
    if avoiding_path:
        while avoiding_path[-1] != target:
            avoiding_path.append(next(n for n in steps[avoiding_path[-1]] if avoiding[n]))

    # On the full DAG the two longest segments can also be joined at via.
    via_reachable = via in reachable[root] and target in reachable[via]
    longest_via = 0
    if via_reachable:
        for start, end in ((root, via), (via, target)):
            longest = {end: 0}
            for source in order:
                hops = [longest[n] + 1 for n in report["edges"].get(source, {}) if n in longest]
                if hops:
                    longest[source] = max(hops)
            longest_via += longest[start]

    return {
        "graph_id": report["graph_id"], "scope": report["scope"], "root": root,
        "target": target, "via": via, "distance": distance[root],
        "shortest_count": str(prefixes[target]), "via_reachable": via_reachable,
        "longer_via_reachable": longest_via > distance[root],
        "via_count": str(via_count), "via_path": via_path,
        "avoiding_count": str(avoiding[root]), "avoiding_path": avoiding_path,
    }


def shortest_preferred(filename, root, target, through, avoid, *, points=False, removals=False,
                       other_through=(), other_avoid=(), pareto=False, losses=(), relax_one=False,
                       relax_pareto=False, relax_for_two=False):
    keys = [root, target, *through, *avoid]
    desired, avoided = set(through), set(avoid)
    second = None
    if other_through or other_avoid:
        other_keys = [root, target, *other_through, *other_avoid]
        if len(set(other_keys)) != len(other_keys):
            raise ValueError("duplicate entry in second setting")
        second = set(other_through), set(other_avoid)
        if second == (desired, avoided):
            raise ValueError("expected two distinct preference settings")
        keys.extend(set(other_keys) - set(keys))
    elif pareto:
        raise ValueError("--pareto requires --other-through or --other-avoid")
    elif losses:
        raise ValueError("--loss requires --other-through or --other-avoid")
    if relax_one and not losses:
        raise ValueError("--relax-one requires --loss")
    if relax_pareto and not losses:
        raise ValueError("--relax-pareto requires --loss")
    if relax_for_two and not losses:
        raise ValueError("--relax-for-two requires --loss")
    for limits in losses:
        if len(limits) != 4 or any(type(n) is not int or n < 0 for n in limits):
            raise ValueError("--loss requires four nonnegative integers")
    report, _, order, _ = read_layer_graph(filename, keys)
    distance, steps = shortest_steps(report, order, target)
    if root not in distance:
        raise ValueError("target unreachable from root")

    active = {root}
    for source in reversed(steps):
        if source in active:
            active.update(steps[source])

    dag = {n: children for n, children in steps.items() if n in active and n != target}

    def suffix_counts(transitions, intersect=None):
        counts = {target: 1}
        for source, children in transitions.items():
            if intersect is not None:
                children = set(children).intersection(intersect[source])
            counts[source] = sum(counts[n] for n in children)
        return counts

    def include(source, score, desired, avoided):
        return score[0] + (source in avoided), score[1] - (source in desired)

    def optimal(desired, avoided, removed=None):
        # Minimize (violations, -hits) including the suffix's starting module.
        scores = {target: (0, 0)}
        onward = {}
        for source, children in dag.items():
            best = min(scores[n] for n in children)
            onward[source] = [n for n in children if scores[n] == best]
            scores[source] = best if source == removed else include(source, best, desired, avoided)

        counts = suffix_counts(onward)
        path = []
        source = root
        while source != target:
            child = onward[source][0]  # First canonical step among tied suffixes.
            path.append({"from": source, "to": child, "kinds": report["edges"][source][child]})
            source = child

        visits = {}
        if points or removals:
            # Only prefixes following tied best steps can pair with optimal suffixes.
            prefixes = Counter({root: 1})
            for source in reversed(onward):
                if source in prefixes:
                    for child in onward[source]:
                        prefixes[child] += prefixes[source]
            visits = {n: prefixes[n] * counts[n] for n in active - {root, target}}
        return scores[root], counts[root], onward, path, visits

    totals = suffix_counts(dag)
    score, optimal_count, original, path, visits = optimal(desired, avoided)
    visited = {edge["to"] for edge in path}
    result = {
        "graph_id": report["graph_id"], "scope": report["scope"], "root": root,
        "target": target, "distance": distance[root], "shortest_count": str(totals[root]),
        "through": sorted(desired), "avoid": sorted(avoided),
        "avoid_violations": score[0], "desired_hits": -score[1],
        "optimal_count": str(optimal_count), "path": path,
        "missed_through": sorted(desired - visited), "violated_avoid": sorted(avoided & visited),
    }
    if points:
        result["points"] = {
            n: {"count": str(count), "mandatory": count == optimal_count}
            for n, count in visits.items()
        }
    if removals:
        mandatory = {n for n in visits if visits[n] == optimal_count}
        result["removals"] = {}
        for key in sorted(desired | avoided):
            _, count, onward, new_path, new_visits = optimal(desired, avoided, key)
            new_mandatory = {n for n in new_visits if new_visits[n] == count}
            shared = suffix_counts(original, onward)
            result["removals"][key] = {
                "condition": "through" if key in desired else "avoid",
                "optimal_count": str(count), "shared_optimal_count": str(shared[root]),
                "path": new_path, "path_changed": new_path != path,
                "became_mandatory": sorted(new_mandatory - mandatory),
                "no_longer_mandatory": sorted(mandatory - new_mandatory),
            }
    if second is not None:
        other_score, count, other, other_path, _ = optimal(*second)
        shared = suffix_counts(original, other)
        compatible = shared[root] > 0
        prefix = []
        source = root
        while source != target:
            # A common step may lead to a later split with no shared completion.
            allowed = set(other[source])
            child = next(
                (n for n in original[source] if n in allowed and (not compatible or shared[n])),
                None,
            )
            if child is None:
                break
            prefix.append({"from": source, "to": child, "kinds": report["edges"][source][child]})
            source = child
        result["comparison"] = {
            "through": sorted(second[0]), "avoid": sorted(second[1]),
            "avoid_violations": other_score[0], "desired_hits": -other_score[1],
            "optimal_count": str(count), "path": other_path,
            "compatible": compatible, "shared_optimal_count": str(shared[root]),
            "shared_path": prefix if compatible else None,
            "divergence": None if compatible else {
                "prefix": prefix, "at": source,
                "first_next": original[source], "second_next": other[source],
            },
        }
        show_pareto = pareto and not compatible
        if losses or show_pareto:
            # With loss limits, keep pairs in order of their first canonical route.
            states = {target: {((0, 0), (0, 0)): (1, None, None)}}
            for source, children in dag.items():
                counts = Counter()
                first_child = {}
                for child in children:
                    for pair, (ways, _, _) in states[child].items():
                        counts[pair] += ways
                        first_child.setdefault(pair, child)

                states[source] = {}
                for pair, ways in counts.items():
                    left, right = pair
                    key = include(source, left, desired, avoided), include(source, right, *second)
                    states[source][key] = ways, first_child[pair], pair

                # Loss limits need every score pair, even when also showing Pareto.
                if show_pareto and (not losses or source == root):
                    frontier = {}
                    best_second = None
                    for pair in sorted(states[source]):
                        if best_second is None or pair[1] < best_second:
                            best_second = pair[1]
                            frontier[pair] = states[source][pair]
                    if not losses:
                        states[source] = frontier

            witnesses = []
            if losses:
                def fits(required, increases):
                    return all(x <= y for x, y in zip(required, increases))

                bounded = result["comparison"]["bounded"] = []
                optima = (*score, *other_score)
                names = ("first.extra_violations", "first.lost_hits",
                         "second.extra_violations", "second.lost_hits")
                for limits in losses:
                    count = 0
                    row = {"limits": limits, "path": None}
                    recoveries = [(None, 0, None)] * 4
                    plans = {}
                    required = {}
                    # Scores store negative hits, so a lost hit raises the score by one.
                    caps = [best + limit for best, limit in zip(optima, limits)]
                    for pair, (ways, _, _) in states[root].items():
                        left, right = pair
                        excess = tuple(max(0, v - cap) for v, cap in zip((*left, *right), caps))
                        if relax_for_two:
                            required[pair] = excess
                        if relax_pareto or relax_for_two:
                            total, first = plans.get(excess, (0, pair))
                            plans[excess] = total + ways, first
                        if not any(excess):
                            if not count:
                                witnesses.append((row, pair))
                            count += ways
                        elif relax_one and excess.count(0) == 3:
                            increase = max(excess)
                            i = excess.index(increase)
                            minimum, total, first = recoveries[i]
                            if minimum is None or increase < minimum:
                                recoveries[i] = increase, ways, pair
                            elif increase == minimum:
                                recoveries[i] = increase, total + ways, first
                    row["count"] = str(count)
                    if relax_one:
                        row["relaxations"] = []
                        for name, (increase, total, first) in zip(names, recoveries):
                            option = {
                                "limit": name, "increase": increase, "count": str(total), "path": None,
                            }
                            row["relaxations"].append(option)
                            if first is not None:
                                witnesses.append((option, first))
                    if relax_pareto:
                        minima = row["minimal_relaxations"] = []
                        # A dominator sorts earlier. At a minimum only equal excesses fit.
                        for vector in sorted(plans):
                            if any(fits(plan["increases"], vector) for plan in minima):
                                continue
                            total, first = plans[vector]
                            option = {"increases": list(vector), "count": str(total)}
                            minima.append(option)
                            witnesses.append((option, first))
                    if relax_for_two:
                        minima = row["two_path_relaxations"] = []
                        # A group with two routes already suffices. Joining it with
                        # another group cannot yield a smaller increase.
                        candidates = {v for v, (total, _) in plans.items() if total >= 2}
                        if count < 2:
                            singles = plans.keys() - candidates
                            for a, b in combinations(singles, 2):
                                candidates.add(tuple(map(max, a, b)))
                        for vector in sorted(candidates):
                            if any(fits(plan["increases"], vector) for plan in minima):
                                continue
                            allowed = {p for p, need in required.items() if fits(need, vector)}
                            total = sum(states[root][p][0] for p in allowed)
                            paths = []
                            # Each child starts a block of qualifying suffixes. The
                            # source contribution is fixed across all its children.
                            for rank in (0, 1):
                                path = []
                                source, pairs = root, allowed
                                while source != target:
                                    suffixes = {states[source][p][2] for p in pairs}
                                    for child in dag[source]:
                                        pairs = suffixes.intersection(states[child])
                                        ways = sum(states[child][p][0] for p in pairs)
                                        if rank < ways:
                                            break
                                        rank -= ways
                                    kinds = report["edges"][source][child]
                                    path.append({"from": source, "to": child, "kinds": kinds})
                                    source = child
                                paths.append(path)
                            minima.append({
                                "increases": list(vector), "count": str(total), "paths": paths,
                            })
                    bounded.append(row)
            if show_pareto:
                result["comparison"]["pareto"] = []
                for pair, (ways, _, _) in frontier.items():
                    row = {"count": str(ways)}
                    for name, value, best in zip(("first", "second"), pair, (score, other_score)):
                        row[name] = {
                            "avoid_violations": value[0], "desired_hits": -value[1],
                            "extra_violations": value[0] - best[0], "lost_hits": value[1] - best[1],
                        }
                    result["comparison"]["pareto"].append(row)
                    witnesses.append((row, pair))
            for row, pair in witnesses:
                row["path"] = []
                source, remaining = root, pair
                while source != target:
                    _, child, remaining = states[source][remaining]
                    kinds = report["edges"][source][child]
                    row["path"].append({"from": source, "to": child, "kinds": kinds})
                    source = child
    return result


def shortest_waypoints(filename, root, target, first, second):
    report, _, order, reachable = read_layer_graph(filename, [root, target, first, second])
    distance, steps = shortest_steps(report, order, target)
    if root not in distance:
        raise ValueError("target unreachable from root")

    # Each suffix includes its starting module. Bits record which waypoints it visits.
    bits = {first: 1, second: 2}
    edges = report["edges"]
    totals = {target: 1}
    counts = {target: Counter({0: 1})}
    longest = {target: {0: 0}}
    for source, children in steps.items():
        if source == target or (source != root and source not in reachable[root]):
            continue
        bit = bits.get(source, 0)
        totals[source] = sum(totals[n] for n in children)
        counts[source] = Counter()
        for child in children:
            for mask, count in counts[child].items():
                counts[source][mask | bit] += count

        # Only the length check can take edges outside the shortest DAG.
        lengths = {}
        for child in edges[source]:
            for mask, length in longest.get(child, {}).items():
                state = mask | bit
                lengths[state] = max(lengths.get(state, 0), length + 1)
        longest[source] = lengths

    if sum(counts[root].values()) != totals[root]:
        raise ValueError("inconsistent shortest route partition")

    # Take the first matching suffix and clear each waypoint as we enter it.
    classes = {}
    for mask, name in enumerate(("neither", "first_only", "second_only", "both")):
        count = counts[root][mask]
        path = []
        source, remaining = root, mask
        while count and source != target:
            child = next(n for n in steps[source] if counts[n][remaining])
            path.append({"from": source, "to": child, "kinds": edges[source][child]})
            remaining ^= bits.get(child, 0)
            source = child
        classes[name] = {
            "count": str(count), "path": path or None,
            "longer_reachable": longest[root].get(mask, 0) > distance[root],
        }
    return {
        "graph_id": report["graph_id"], "scope": report["scope"], "root": root,
        "target": target, "first": first, "second": second, "distance": distance[root],
        "shortest_count": str(totals[root]), "classes": classes,
    }


def compare_reachability(before, after, root, target):
    if posixpath.samefile(before, after):
        raise ValueError("expected two independently saved reports")
    keys = [root, target]
    left, selected, left_order, _ = read_layer_graph(before, keys)
    right, other, right_order, _ = read_layer_graph(after, keys)
    if left["scope"] != right["scope"] or selected != other:
        raise ValueError("different scopes or selected modules")
    for key in selected.union(keys):
        if any(left["nodes"][key][field] != right["nodes"][key][field]
               for field in ("path", "version", "package")):
            raise ValueError("inconsistent module identity across reports")
    if left["graph_id"] == right["graph_id"] and (
        left["nodes"] != right["nodes"] or left["edges"] != right["edges"]
    ):
        raise ValueError("conflicting graphs with the same graph_id")

    result = {"scope": left["scope"], "root": root, "target": target}
    for side, graph, order in (("before", left, left_order), ("after", right, right_order)):
        distance, steps = shortest_steps(graph, order, target)
        path = []
        if root in distance:
            source = root
            while source != target:
                dest = steps[source][0]
                path.append({"from": source, "to": dest, "kinds": graph["edges"][source][dest]})
                source = dest
        result[side] = {"graph_id": graph["graph_id"], "reachable": root in distance,
                        "path": path or None}
    result["changed"] = result["before"]["reachable"] != result["after"]["reachable"]
    return result


def read_layer_graph(filename, keys):
    report, selected, order, reachable = read_capture(filename, "layers", keys)
    edges = report["edges"]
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
    return report, selected, order, reachable


def show_layers(filename, target):
    report, selected, order, reachable = read_layer_graph(filename, [target])
    nodes, edges = report["nodes"], report["edges"]
    core, command = nodes["core"], report["command"]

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
        if args[:1] == ["--shortest-preferred"]:
            parser = argparse.ArgumentParser(prog=f"{sys.argv[0]} {args[0]}", allow_abbrev=False)
            parser.add_argument("report")
            parser.add_argument("root")
            parser.add_argument("target")
            parser.add_argument("--through", nargs="+", action="extend", default=[])
            parser.add_argument("--avoid", nargs="+", action="extend", default=[])
            parser.add_argument("--other-through", nargs="+", action="extend", default=[])
            parser.add_argument("--other-avoid", nargs="+", action="extend", default=[])
            parser.add_argument(
                "--pareto", action="store_true", help="show trade-offs for incompatible settings"
            )
            parser.add_argument(
                "--loss", nargs=4, type=int, action="append", default=[],
                metavar=("V", "H", "OTHER_V", "OTHER_H"),
                help="cap extra violations and lost hits for each setting (repeatable)",
            )
            parser.add_argument(
                "--relax-one", action="store_true", help="recover routes by raising one --loss limit"
            )
            parser.add_argument(
                "--relax-pareto", action="store_true", help="show minimal joint increases to --loss"
            )
            parser.add_argument(
                "--relax-for-two", action="store_true", help="show minimal raises for two routes"
            )
            parser.add_argument(
                "--points", action="store_true", help="count optimal routes per intermediate module"
            )
            parser.add_argument(
                "--removals", action="store_true", help="compare optima after dropping each condition"
            )
            opts = parser.parse_args(args[1:])
            result = shortest_preferred(
                opts.report, opts.root, opts.target, opts.through, opts.avoid,
                points=opts.points, removals=opts.removals, pareto=opts.pareto,
                other_through=opts.other_through, other_avoid=opts.other_avoid, losses=opts.loss,
                relax_one=opts.relax_one, relax_pareto=opts.relax_pareto,
                relax_for_two=opts.relax_for_two,
            )
            print(json.dumps(result, sort_keys=True, indent=2))
            sys.exit(0)
        if args[:1] == ["--shortest-waypoints"]:
            if len(args) != 6:
                sys.exit("usage: analysis_consumers.py --shortest-waypoints REPORT ROOT TARGET FIRST SECOND")
            print(json.dumps(shortest_waypoints(*args[1:]), sort_keys=True, indent=2))
            sys.exit(0)
        if args[:1] == ["--shortest-via"]:
            if len(args) != 5:
                sys.exit("usage: analysis_consumers.py --shortest-via REPORT ROOT TARGET VIA")
            print(json.dumps(shortest_via(*args[1:]), sort_keys=True, indent=2))
            sys.exit(0)
        if args[:1] == ["--shortest-routes"]:
            if len(args) != 5:
                sys.exit("usage: analysis_consumers.py --shortest-routes REPORT ROOT TARGET RANK")
            print(json.dumps(shortest_routes(*args[1:]), sort_keys=True, indent=2))
            sys.exit(0)
        if len(args) == 5 and args[0] == "--compare-reachability":
            print(json.dumps(compare_reachability(*args[1:]), indent=2))
            sys.exit(0)
        if len(args) == 3 and args[0] == "--layers":
            show_layers(args[1], args[2])
            sys.exit(0)
        if len(args) >= 4 and args[0] == "--entries":
            show_entries(args[1], args[2:])
            sys.exit(0)
        if len(args) == 3 and args[1] == "--policy":
            print(json.dumps(policy_index(args[0], args[2]), indent=2, allow_nan=False))
            sys.exit(0)
        if len(args) != 2 or args[0] in ("--layers", "--entries", "--compare-reachability"):
            sys.exit("usage: analysis_consumers.py [--layers] REPORT ID | "
                     "--shortest-routes REPORT ROOT TARGET RANK | "
                     "--shortest-via REPORT ROOT TARGET VIA | "
                     "--shortest-waypoints REPORT ROOT TARGET FIRST SECOND | "
                     "--shortest-preferred REPORT ROOT TARGET [--through KEY ...] "
                     "[--avoid KEY ...] [--points] [--removals] "
                     "[--other-through KEY ...] [--other-avoid KEY ...] [--pareto] "
                     "[--loss V H OTHER_V OTHER_H]... [--relax-one] [--relax-pareto] "
                     "[--relax-for-two] | "
                     "--compare-reachability BEFORE AFTER ROOT TARGET | "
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
