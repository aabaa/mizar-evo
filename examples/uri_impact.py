"""List selected modules that might be affected by an edit (Unix, Python 3.11+).

    python3 examples/uri_impact.py "$root" "$saved_sha256" "$original_uri"

Use the absolute package root and the literal file URI from module_source.
Direct users take precedence when a module also reaches the target indirectly.
Keep the checkout fixed. Beside the root directory, keep deps/stdout (successful
deps --all --json), metadata/stdout (locked offline Cargo metadata v1) and
SHA256SUMS from the same snapshot. Use sha256sum lines with ./ paths for both
reports, Cargo.toml, Cargo.lock and all owned src/**/*.miz files relative to
that parent. Pass the trusted original digest of SHA256SUMS, never a fresh
digest after editing. This binds raw bytes even where Session normalizes text.
It assumes authentic inputs and cannot detect concurrent changes reliably.
"""

from collections import Counter
from graphlib import TopologicalSorter
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import stat
import sys
import tomllib


def unique(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError("duplicate identity or field")
        result[key] = value
    return result


def checked(path, digest):
    info = path.lstat()
    if not stat.S_ISREG(info.st_mode) or info.st_nlink != 1:
        raise ValueError("expected an unaliased regular file")
    data = path.read_bytes()
    if sha256(data).hexdigest() != digest:
        raise ValueError("snapshot bytes changed")
    return data


def count(value, expected):
    if type(value) is not int or value != expected:
        raise ValueError("inconsistent graph count")


if len(sys.argv) != 4 or os.name != "posix":
    sys.exit("usage on Unix: uri_impact.py ROOT SHA256_OF_SHA256SUMS ORIGINAL_URI")
_, directory, pin, uri = sys.argv
try:
    root = Path(directory)
    if str(root.resolve(strict=True)) != directory or "\\" in directory:
        raise ValueError("expected the original absolute package root")
    base = root.parent
    sums = checked(base / "SHA256SUMS", pin).decode().splitlines()
    entries = (line.split("  ", 1) for line in sums)
    hashes = unique((name, digest) for digest, name in entries)

    # Only caller-fixed locations and local directory entries supply paths.
    # Never open a URI, checksum entry, Cargo ID or metadata path.
    def original(path):
        return checked(path, hashes["./" + str(path.relative_to(base))])

    for folder in ("deps", "metadata"):
        if not stat.S_ISDIR((base / folder).lstat().st_mode):
            raise ValueError("expected original report directories")
    graph = json.loads(original(base / "deps/stdout"), object_pairs_hook=unique)
    cargo = json.loads(original(base / "metadata/stdout"), object_pairs_hook=unique)
    original(root / "Cargo.lock")
    manifest = root / "Cargo.toml"
    package = tomllib.loads(original(manifest).decode())["package"]
    packages = unique((p["id"], p) for p in cargo["packages"])
    owner = cargo["resolve"]["root"]
    local = packages[owner]
    if (
        type(cargo["version"]) is not int or cargo["version"] != 1
        or cargo["workspace_root"] != directory or not isinstance(cargo["workspace_members"], list)
        or cargo["workspace_members"].count(owner) != 1 or not owner.strip()
        or local["source"] is not None or local["name"] == "core"
        or local["manifest_path"] != str(manifest)
        or sum(Path(p["manifest_path"]) == manifest for p in packages.values()) != 1
        or local["name"] != package["name"] or local["version"] != package["version"]
    ):
        raise ValueError("missing or ambiguous package owner")
    if (
        type(graph["schema_version"]) is not int or graph["schema_version"] != 1
        or graph["command"] != "deps" or graph["scope"] != "all"
        or graph["success"] is not True or graph["complete"] is not True
        or "error" in graph or graph["violations"] != []
        or not re.fullmatch("[0-9a-f]{64}", graph["graph_id"])
        or graph["reverse_scope"] != "distinct reaching modules in selected closure"
    ):
        raise ValueError("expected a successful complete v1 deps --all snapshot")
    nodes, edges = graph["nodes"], graph["edges"]
    selected = unique((row["module"], row) for row in graph["modules"])
    if nodes["core"]["path"] != "core" or nodes.keys() - {"core"} != edges.keys():
        raise ValueError("incomplete graph")
    for key, direct in edges.items():
        node = nodes[key]
        pkg = packages[node["package"]]
        if (
            not pkg["id"].strip() or not pkg["version"].strip() or not pkg["name"].strip()
            or key != f'{node["path"]}@{pkg["version"]}#{pkg["id"]}'
            or node["version"] != pkg["version"] or not node["path"].startswith(pkg["name"] + ".")
            or not re.fullmatch("[0-9a-f]{64}", node["source_hash"])
            or (key in selected) != (pkg["id"] == owner)
            or "core" not in direct or direct.keys() - nodes.keys()
            or any(kinds not in (["import"], ["import", "re-export"]) for kinds in direct.values())
        ):
            raise ValueError("inconsistent module, ownership or edge")

    # Reconstruct the same forward mapping as module_source. No URI decoding,
    # path normalization of the query, or matching by name or hash alone.
    src = root / "src"
    pending = [src]
    remaining = set(selected)
    target = None
    while pending:
        folder = pending.pop()
        if not stat.S_ISDIR(folder.lstat().st_mode):
            raise ValueError("unsupported source directory")
        children = list(folder.iterdir())
        if folder / "Cargo.toml" in children:
            raise ValueError("nested package under src")
        for path in children:
            mode = path.lstat().st_mode
            if "\\" in path.name or not (stat.S_ISDIR(mode) or stat.S_ISREG(mode)):
                raise ValueError("unsupported source entry")
            if stat.S_ISDIR(mode):
                pending.append(path)
            elif path.suffix == ".miz":
                stem = path.relative_to(src).with_suffix("")
                if any("." in part for part in stem.parts):
                    raise ValueError("ambiguous module path")
                name = ".".join((local["name"], *stem.parts))
                key = f'{name}@{local["version"]}#{owner}'
                if key not in remaining or nodes[key]["path"] != name:
                    raise ValueError("ambiguous or unselected source")
                remaining.remove(key)
                original(path)
                if path.as_uri() == uri:
                    if target is not None:
                        raise ValueError("ambiguous URI")
                    target = key
    if remaining or target is None:
        raise ValueError("missing selected source or exact original URI")

    # Reachability is per identity, including re-exports and diamonds.
    reach = {"core": set()}
    reverse = Counter()
    for key in TopologicalSorter(edges).static_order():
        if key != "core":
            direct = edges[key]
            reach[key] = set(direct).union(*(reach[n] for n in direct))
            reverse.update(reach[key])
    if set(selected).union(*(reach[n] for n in selected)) != nodes.keys():
        raise ValueError("graph differs from selected closure")
    for key, node in nodes.items():
        count(node["reverse_count"], reverse[key])
    for key, row in selected.items():
        count(row["direct_count"], len(edges[key]))
        count(row["transitive_count"], len(reach[key]))
        if row["direct"] != edges[key] or sorted(row["reachable"]) != sorted(reach[key]):
            raise ValueError("inconsistent selected dependencies")
except (OSError, ValueError, KeyError, TypeError, AttributeError, RuntimeError) as error:
    sys.exit(f"unknown impact: {error}")

users = {key for key in selected if target in reach[key]}
direct_users = {key for key in users if target in edges[key]}
print(json.dumps({
    "graph_id": graph["graph_id"], "scope": graph["scope"],
    "uri": uri, "module": target,
    "potential_selected_users": {
        "direct": sorted(direct_users), "indirect_only": sorted(users - direct_users),
    },
    "limits": "This query runs no build, policy check or proof validation. "
              "Proof use and users outside this graph are unknown.",
}, indent=2))
