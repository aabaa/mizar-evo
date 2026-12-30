"""Inspect a saved deps graph with Python 3.9+.

At a locked package root, keep a successful capture. To find direct and
indirect consumers, copy one full node key including its package suffix
from the list (keys can contain spaces).

    cargo mizar deps --all --json > graph.json && jq -r '.edges | keys[]' graph.json
    python3 /path/to/examples/analysis_consumers.py graph.json 'path@version#package'

To compare all dependencies reachable from one source, copy both full keys
from a single direct edge in .edges. The virtual removal skips the whole
recorded pair, including any re-export. Aliases and repeated imports can
collapse into one pair. Occurrences cannot be selected and core always stays.

    jq -r '.edges | to_entries[] | .key as $s | .value | keys[] | select(. != "core") | [$s, .] | @tsv' graph.json
    python3 /path/to/examples/analysis_consumers.py graph.json --remove-pair 'SOURCE' 'TARGET'

For a narrower graph, capture with --file src/example.miz instead of --all.
Selected modules are the roots of the query scope. Dependency rows include
other modules in their closure. Each consumer appears in just one group,
even when it has several shortest paths or a longer alternative.
Use a trusted, unedited report. Its snapshot cannot be authenticated offline.
The one-key query prints every shortest route, which can be exponential.
The pair query uses sets only and leaves the report and sources unchanged.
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


pair_source = None
if len(sys.argv) == 5 and sys.argv[2] == "--remove-pair":
    pair_source, target = sys.argv[3:]
elif len(sys.argv) == 3:
    target = sys.argv[2]
else:
    sys.exit("usage: analysis_consumers.py REPORT [--remove-pair SOURCE] TARGET (full keys only)")
try:
    with open(sys.argv[1], encoding="utf-8") as stream:
        # Reject Python's non-JSON numeric extensions (NaN and infinities).
        report = json.load(stream, object_pairs_hook=unique_object,
                           parse_constant=int if pair_source is not None else None)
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
    if pair_source is not None and "core" in (pair_source, target):
        raise ValueError("implicit core cannot be removed")
    if target not in nodes or target == "core":
        raise ValueError("expected an exact versioned node key in this closure")
    if nodes["core"]["path"] != "core" or edges.keys() != nodes.keys() - {"core"}:
        raise ValueError("incomplete edge table")
    if pair_source is not None:
        if pair_source not in edges or target not in edges[pair_source]:
            raise ValueError("expected one recorded direct pair of exact versioned keys")
        if (nodes["core"]["edition"] != "2026"
                or not re.fullmatch(r"[0-9a-f]{64}", nodes["core"]["interface_digest"])
                or report["units"]["counts"] != "distinct identities"
                or type(report["policy_active"]) is not bool or report["violations"] != []):
            raise ValueError("inconsistent deps metadata")
    package_versions = {}
    for key, direct in edges.items():
        node = nodes[key]
        if key != f'{text(node["path"])}@{text(node["version"])}#{text(node["package"])}':
            raise ValueError("inconsistent module identity")
        version = node["version"]
        if package_versions.setdefault(node["package"], version) != version:
            raise ValueError("inconsistent versions for the same package ID")
        if pair_source is not None:
            aliases = node["core_aliases"]
            if (not re.fullmatch(r"[0-9a-f]{64}", node["source_hash"])
                    or not isinstance(aliases, list) or aliases != sorted({text(a) for a in aliases})):
                raise ValueError("invalid source hash or core aliases")
        if not isinstance(direct, dict) or "core" not in direct or direct.keys() - nodes.keys():
            raise ValueError("missing or unknown dependency")
        if any(kinds not in (["import"], ["import", "re-export"]) for kinds in direct.values()):
            raise ValueError("unknown edge kinds")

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
        if pair_source is None:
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
    if scope != "all" and len(selected) != 1:
        raise ValueError("expected one selected file")
    if pair_source is not None and scope != "all":
        path = first["path"].partition(".")[2].replace(".", "/")
        if not ("/" + posixpath.normpath(scope.replace("\\", "/"))).endswith(f"/src/{path}.miz"):
            raise ValueError("file scope does not match the selected module")
except (OSError, ValueError, KeyError, TypeError, RecursionError) as error:
    sys.exit(f"unknown reachability: {error}")

print(f'graph_id={report["graph_id"]} scope={json.dumps(scope)} complete=true')
if pair_source is not None:
    direct = edges[pair_source]
    kinds = "+".join(direct[target])
    print("Virtual removal of recorded pair", json.dumps(pair_source), f"--{kinds}-->", json.dumps(target))
    print("Saved closure only. Implicit core stays. Import occurrences, deletion safety,"
          " rebuild and policy outcomes are unknown.")
    # In a DAG no successor can revisit the source. Its visited set therefore
    # stays valid even when the omitted target is reached by a longer route.
    before = reachable[pair_source]
    remaining = direct.keys() - {target}
    after = remaining.union(*(reachable[n] for n in remaining))
    print(f"Distinct dependencies from source: before={len(before)} after={len(after)}")
    for heading, group in (("Lost", before - after), ("Still reachable", after)):
        print(heading, len(group))
        for key in sorted(group, key=lambda n: (nodes[n]["path"], n)):
            print(" ", json.dumps(key))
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
