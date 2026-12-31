"""Browse the original #467 capture offline with Python 3.9+.

Internal check only. A normal checkout lacks the author's pinned manifest
and original files. Use the author's absolute evidence/alpha51 directory as CAPTURE.

    python3 examples/witness_occurrences.py "$CAPTURE" file src/relay.miz
    python3 examples/witness_occurrences.py "$CAPTURE" violation 1:2

File selection also accepts the exact saved source URI. Violation and hop
numbers start at one. Omit the hop for all saved locations of a violation.
Follow location IDs in either direction within this file. Import ordinals
and half-open byte offsets start at zero. Subranges belong to their import.
Implicit core and count limits have no explicit occurrence.

The #467 manifest binds these saved reports and original bytes together.
This checks correspondence on a trusted fixed checkout only. A shared
location does not predict the effect of an edit.
"""

from hashlib import sha256
import json
from pathlib import Path
import sys


# SHA256SUMS recorded by 3dd4aa923. No input path comes from a report or URI.
MANIFEST = "08a1383277567841b4cbb59fc616f0c36bc9fce2ae32844304566decbe3a3e43"


def read(path, digest):
    if not path.is_absolute() or path.resolve(strict=True) != path or not path.is_file():
        raise ValueError(f"expected original regular file {path}")
    raw = path.read_bytes()
    if sha256(raw).hexdigest() != digest:
        raise ValueError(f"changed capture input {path}")
    return raw


def view(capture, mode, choice):
    manifest = read(capture / "SHA256SUMS", MANIFEST)
    entries = (line.split("  ./", 1) for line in manifest.decode().splitlines())
    hashes = {name: digest for digest, name in entries}

    def saved(name):
        return read(capture / name, hashes[name])

    lookup = json.loads(saved("lookup/stdout"))
    check = json.loads(saved("deps-check/stdout"))
    if lookup["graph_id"] != check["graph_id"]:
        raise ValueError("different graphs")

    # Bind both ends by forward path. The Session hash is distinct from
    # the manifest SHA-256 of the unmodified file.
    root = capture / "tidal51"
    source = "src/relay.miz"
    (owner, uri, source_hash), = {
        (edge["from"], edge["source_uri"], edge["source_hash"]) for edge in lookup["locations"]
    }
    if uri != (root / source).as_uri() or source_hash != check["nodes"][owner]["source_hash"]:
        raise ValueError("inconsistent original file")
    if mode == "file" and choice not in (source, uri):
        raise ValueError("no saved locations for this file")
    raw = saved("tidal51/" + source)
    saved("tidal51/src/depth.miz")

    occurrences = {}
    violations = {}
    for edge in lookup["locations"]:
        target = edge["to"]
        if edge["kinds"] != check["edges"][owner][target]:
            raise ValueError("inconsistent edge")
        if target != "core" and (
            edge["target_uri"] != (root / "src/depth.miz").as_uri()
            or edge["target_hash"] != check["nodes"][target]["source_hash"]
        ):
            raise ValueError("inconsistent target")

        # Collect every related hop before filtering by violation.
        pairs = set()
        for witness in edge["witnesses"]:
            number, hop = witness["violation"], witness["hop"]
            record = check["violations"][number - 1]
            step = record["witness"][hop - 1:hop + 1]
            if witness["record"] != record or step != [owner, target]:
                raise ValueError("inconsistent witness hop")
            pair = (number, hop)
            pairs.add(pair)
            violations[pair] = dict(witness, implicit_core=edge["implicit_core"])

        items = [dict(kind="import", **item) for item in edge["imports"]]
        items.extend(dict(kind="re-export", range=r) for r in edge["re_exports"])
        for item in items:
            for field in ("range", "alias", "branch_base", "branch_member"):
                if field not in item:
                    continue
                span = item[field]
                start, end = span["start"], span["end"]
                if not 0 <= start < end <= len(raw) or raw[start:end] != span["text"].encode():
                    raise ValueError(f"invalid original {field}")

            # Within this file only identical target, kind and full binding merge.
            item.update(to=target, target_uri=edge["target_uri"], target_hash=edge["target_hash"])
            key = json.dumps(item, sort_keys=True)
            row = occurrences.setdefault(key, dict(item, witnesses=set()))
            row["witnesses"].update(pairs)

    for limit in lookup["count_limits"]:
        if limit["record"] != check["violations"][limit["violation"] - 1]:
            raise ValueError("inconsistent count limit")
        violations[limit["violation"], None] = dict(limit, count_limit=True)

    selected = {}
    for pair, violation in sorted(violations.items()):
        number, hop = pair
        if mode == "file" or choice == str(number) or (hop and choice == f"{number}:{hop}"):
            selected[pair] = dict(violation, locations=[])
    if not selected:
        raise ValueError("no such saved violation or hop")

    locations = {}
    ordered = sorted(occurrences.values(), key=lambda row: row["range"]["start"])
    for index, row in enumerate(ordered, 1):
        pairs = row["witnesses"]
        if pairs.isdisjoint(selected):
            continue
        label = f"L{index}"
        for pair in pairs.intersection(selected):
            selected[pair]["locations"].append(label)
        row["witnesses"] = [dict(violation=n, hop=h) for n, h in sorted(pairs)]
        locations[label] = row

    return dict(
        graph_id=lookup["graph_id"], snapshot=lookup["snapshot"],
        policy_success=lookup["policy_success"], module=owner,
        source_uri=uri, source_hash=source_hash,
        occurrences=locations, violations=list(selected.values()),
    )


if __name__ == "__main__":
    if len(sys.argv) != 4 or sys.argv[2] not in ("file", "violation"):
        sys.exit("usage: witness_occurrences.py CAPTURE (file SOURCE | violation NUMBER[:HOP])")
    try:
        print(json.dumps(view(Path(sys.argv[1]), *sys.argv[2:]), indent=2))
    except (OSError, ValueError, KeyError) as error:
        sys.exit(f"unavailable: {error}")
