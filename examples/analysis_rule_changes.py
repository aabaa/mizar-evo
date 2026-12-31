"""Compare trusted, immutable v1 captures offline with Python 3.11+.

    python3 -I -B examples/analysis_rule_changes.py DEPS1 CHECK1 DEPS2 CHECK2
    python3 -I -B examples/analysis_rule_changes.py --sealed DIRECTORY INDEX_SHA256

Four files alone establish only observed reports. With different graph IDs
these remain two unpaired lists. For a policy edit use a trusted SHA-256 of
paired-inputs.json from the original capture, never a new inventory of live
files. See analysis_policy_edit.md for the single-package example.

The index maps relative names to SHA-256. Keep Cargo.lock and input/src/
beside before/ and after/. Each side holds Cargo.toml, FROZEN (owner, argv,
hashes and inventory), paired.json (files, graph_id and rows), and the
metadata, deps and deps-check directories (argv, cwd, exit, stdout, before
and after inventories). These records bind observations, not producer-time
bytes. The caller vouches for capture order, authenticity and immutability.

Row numbers refer to violations, origin indices to manifest rule arrays,
both starting at one. Unknown origins never assert a declaration pairing.
An existing_direct_edge lists the original kinds, or null for indirect only.
"""

from collections import defaultdict, deque
from hashlib import sha256
import json
from pathlib import Path
import re
import sys
import tomllib

# Make only the sibling helpers available under isolated Python (-I).
sys.path.insert(0, str(Path(__file__).resolve().parent))
from analysis_consumers import read_capture, read_report, shortest_steps, text, unique_object


def canonical(value):
    return json.dumps(value, sort_keys=True, allow_nan=False)


def require(condition, message):
    if not condition:
        raise ValueError(message)


def pair(deps, check, read=None, side=None):
    graph, selected, order, _ = read_capture(deps, "policy")
    if read is None:
        report = read_report(check)
    else:
        require(canonical(read(f"{side}/deps/stdout")) == canonical(graph),
                "graph differs from sealed output")
        report = read(f"{side}/deps-check/stdout")
    rows = report["violations"]
    require(isinstance(rows, list) and graph["policy_active"]
            and canonical(report) == canonical({
                **graph, "command": "deps-check", "success": not rows, "violations": rows,
            }), "expected matching active deps and deps-check reports")
    modules = {m["module"]: m for m in graph["modules"]}
    for module in modules.values():
        require({"complete", "visible_theorems", "other_declarations", "interface_bytes",
                 "reexported_items", "reexport_count", "registrations_by_kind",
                 "cited_theorems", "used_theorems"} <= module["footprint"].keys()
                and text(graph["units"]["interface_bytes"]),
                "missing footprint or units")
    paths = defaultdict(list)
    for row in rows:
        require(row.keys() == {"source", "target", "rule", "witness"}, "unexpected row fields")
        src, dst, rule, path = row["source"], row["target"], text(row["rule"]), row["witness"]
        require(src in selected, "unselected source")
        if dst is None:
            limit = re.fullmatch(r"limit (\S+) max_(direct|transitive)_modules: (\d+) > (\d+)", rule)
            require(path is None and limit and int(limit[3]) == modules[src][limit[2] + "_count"]
                    and int(limit[3]) > int(limit[4]), "inconsistent count limit")
        else:
            require(rule.startswith(("deny ", "allow union ")) and dst in graph["nodes"]
                    and isinstance(path, list) and len(path) >= 2 and path[0] == src
                    and path[-1] == dst, "inconsistent violation")
            paths[dst].append(path)
    for target, group in paths.items():
        steps = shortest_steps(graph, order, target)[1]
        for path in group:
            require(all(steps.get(a, [])[:1] == [b] for a, b in zip(path, path[1:])),
                    "inconsistent saved witness")
    return graph, rows


def saved_side(read, side, graph, rows):
    def saved(name):
        return read(f"{side}/{name}")

    frozen, paired = saved("FROZEN"), saved("paired.json")
    inventory, owner = frozen["inventory"], text(frozen["owner"])
    require(paired["graph_id"] == graph["graph_id"] and canonical(paired["rows"]) == canonical(rows)
            and canonical(paired["files"]) == canonical(inventory), "wrong saved graph or rows")
    metadata = saved("metadata/stdout")
    root = text(metadata["workspace_root"])
    manifest_path = root + "/Cargo.toml"
    require(metadata["resolve"]["root"] == owner, "wrong root package")
    package, = [p for p in metadata["packages"] if p["id"] == owner]
    manifest_bytes = read(f"{side}/Cargo.toml", raw=True)
    manifest = tomllib.loads(manifest_bytes.decode())
    pkg = manifest["package"]
    require(package["manifest_path"] == manifest_path and package["name"] == pkg["name"]
            and package["version"] == pkg["version"]
            and canonical(package["metadata"]) == canonical(pkg["metadata"]),
            "manifest differs from saved owner metadata")
    policy = pkg["metadata"]["mizar"].pop("dependency_policy")
    package["metadata"]["mizar"].pop("dependency_policy")
    require(policy.get("enabled", True) is True and not policy.keys() - {"enabled", "deny", "allow", "limit"},
            "unsupported policy")

    scope = graph["scope"]
    selector = ["--all"] if scope == "all" else ["--file", scope]
    for cmd in ("metadata", "deps", "deps-check"):
        argv = saved(cmd + "/argv")
        if cmd == "metadata":
            require(argv == ["cargo", "metadata", "--format-version", "1", "--locked",
                             "--offline", "--manifest-path", manifest_path], "wrong metadata selection")
        else:
            require(argv == frozen["argv"][cmd] == ["cargo", "mizar", cmd, *selector, "--json"],
                    "wrong saved selection")
        require(read(f"{side}/{cmd}/cwd", raw=True).decode().removesuffix("\n") == root
                and read(f"{side}/{cmd}/exit", raw=True).strip() == (b"1" if cmd == "deps-check" and rows else b"0")
                and all(canonical(saved(cmd + "/" + point)) == canonical(inventory)
                        for point in ("before", "after")), "changed root, status or inventory")

    files = {name: entry[0] for name, entry in inventory.items()}
    for name in ("Cargo.toml", "Cargo.lock"):
        require(name in files, "missing saved manifest or lock")
    for name, digest in files.items():
        path = {"Cargo.toml": f"{side}/Cargo.toml", "Cargo.lock": "Cargo.lock"}.get(name, "input/" + name)
        data = manifest_bytes if name == "Cargo.toml" else read(path, raw=True)
        require(digest == frozen["hashes"][path] == sha256(data).hexdigest(),
                "wrong saved file: " + path)
    for key in graph["edges"]:
        node = graph["nodes"][key]
        prefix, _, suffix = node["path"].partition(".")
        require(node["package"] == owner and node["version"] == pkg["version"]
                and prefix == pkg["name"] and "src/" + suffix.replace(".", "/") + ".miz" in files,
                "selection differs from saved owner or sources")
    manifest_hash = files.pop("Cargo.toml")
    return canonical([metadata, manifest, files]), manifest_hash, policy


def origin(row, policy, nodes):
    if policy is None:
        return "unknown"

    def matches(pattern, node):
        path = nodes[node]["path"]
        return (pattern in ("**", path) or
                pattern.endswith(".**") and (path + ".").startswith(pattern[:-2]))

    label = row["rule"]
    if label.startswith("deny "):
        kind = "deny"
        candidates = [i for i, r in enumerate(policy.get(kind, []), 1)
                      if label == f"deny {r['from']} -> {r['to']}"
                      and matches(r["from"], row["source"]) and matches(r["to"], row["target"])]
    elif label.startswith("limit "):
        kind = "limit"
        _, source, metric, _, _, bound = label.split()
        candidates = [i for i, r in enumerate(policy.get(kind, []), 1)
                      if r["from"] == source and matches(source, row["source"])
                      and r.get(metric.rstrip(":")) == int(bound)]
    else:
        kind = "allow"
        candidates = [i for i, r in enumerate(policy.get(kind, []), 1)
                      if matches(r["from"], row["source"])]
        union = sorted({p for i in candidates for p in policy[kind][i - 1]["to"]})
        require(label == "allow union {" + ", ".join(map(json.dumps, union)) + "}"
                and not any(matches(p, row["target"]) for p in union), "wrong saved allow union")
    require(candidates, "reported rule absent from saved policy")
    return {"kind": kind, "index": candidates[0]} if len(candidates) == 1 else "unknown"


def changes(before, after, edges):
    # Consume full matches before attributing any remaining route differences.
    def key(row):
        return row["rule"], row["source"], row["target"]

    result = {k: [] for k in ("retained", "removed", "added", "route_changed")}
    remaining = {row["row"]: row for row in after}
    for kind, identify in (("retained", lambda r: (key(r), canonical(r["witness"]))),
                           ("route_changed", key)):
        available = defaultdict(deque)
        for row in remaining.values():
            available[identify(row)].append(row["row"])
        unmatched = []
        for row in before:
            matches = available[identify(row)]
            if matches:
                result[kind].append({"before": row, "after": remaining.pop(matches.popleft())})
            else:
                unmatched.append(row)
        before = unmatched
    result["removed"] = [{"before": row, "after": None} for row in before]
    for row in remaining.values():
        result["added"].append({"before": None, "after": row,
                                "existing_direct_edge": edges[row["source"]].get(row["target"])})
    return result


def compare(args):
    read = None
    if args[:1] == ["--sealed"]:
        _, directory, digest = args
        base = Path(directory).resolve()
        index = (base / "paired-inputs.json").read_bytes()
        require(sha256(index).hexdigest() == digest, "wrong saved index digest")
        hashes = json.loads(index, object_pairs_hook=unique_object, parse_constant=int)

        def read(name, raw=False):
            path = base / name
            require(path.resolve() == path and path.is_relative_to(base), "invalid capture path")
            data = path.read_bytes()
            require(sha256(data).hexdigest() == hashes[name], "wrong saved hash: " + name)
            return data if raw else json.loads(data, object_pairs_hook=unique_object, parse_constant=int)

        args = [base / side / cmd / "stdout" for side in ("before", "after")
                for cmd in ("deps", "deps-check")]
    deps1, check1, deps2, check2 = args
    pairs = pair(deps1, check1, read, "before"), pair(deps2, check2, read, "after")
    (first, _), (last, _) = pairs
    require(canonical({**first, "graph_id": last["graph_id"]}) == canonical(last),
            "graph, selection or another shared field changed")
    result = {"basis": "observed report differences"}
    versions, occurrences = [], []
    for side, (graph, rows) in zip(("before", "after"), pairs):
        policy = None
        if read:
            contract, manifest_hash, policy = saved_side(read, side, graph, rows)
            versions.append((contract, manifest_hash, canonical(policy)))
        result[side] = {"graph_id": graph["graph_id"], "policy": policy, "violations": len(rows),
                        "witnesses": len({tuple(r["witness"]) for r in rows if r["witness"]})}
        occurrences.append([{**r, "row": i, "origin": origin(r, policy, graph["nodes"])}
                            for i, r in enumerate(rows, 1)])
    if read:
        (old, h1, p1), (new, h2, p2) = versions
        require(old == new and h1 != h2 and p1 != p2, "expected only a saved policy edit")
        require(first["graph_id"] != last["graph_id"], "changed manifests share a graph_id")
        result["basis"] = "saved policy edit"
    elif first["graph_id"] != last["graph_id"]:
        result["correspondence"] = "unknown"
        result["before"]["rows"], result["after"]["rows"] = occurrences
        return result
    result.update(changes(*occurrences, first["edges"]))
    return result


if __name__ == "__main__":
    try:
        print(canonical(compare(sys.argv[1:])))
    except (OSError, KeyError, ValueError, TypeError, IndexError, AttributeError) as error:
        sys.exit(f"Cannot compare captures: {error}")
