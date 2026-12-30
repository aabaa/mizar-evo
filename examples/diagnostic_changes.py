"""Compare two saved Mizar editor publications offline with Python 3.

From the repository root run
    python3 examples/diagnostic_changes.py examples/harbor.jsonl 69a86c09f6415f03d3fa2c5908151cc0eae67f86e40b73d2a9715d6285e84668

Harbor adds a semicolon before export Beacon and removes one before
theorem Harbor. Both versions display E0041 twice. Expect one exact row,
one removal and one addition. The server reused ID 1 at a different range.

For another trusted single-file mizar lsp session, save the initialize
request, didOpen, publishDiagnostics, didChange and publishDiagnostics
in order, one JSON-RPC body per line. Use full text sync and UTF-16.
Keep the SHA-256 separately at capture time. Optionally append the paths
of both original UTF-8 buffers in order to detect source drift.
The digest binds the saved bytes together. It cannot authenticate a producer.

This example handles nonempty single-line ranges without related locations.
Exact means equal displayed fields, range and raw excerpt in the same scope.
Counts describe rows only. Neither equal rows nor snapshot-local IDs prove
diagnostic continuity, a repair, currentness or verification.
"""

from collections import Counter
from hashlib import sha256
import json
from pathlib import Path
import re
import sys


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def unique(pairs):
    obj = dict(pairs)
    require(len(obj) == len(pairs), "duplicate JSON field")
    return obj


def compare(path, digest, sources):
    raw = Path(path).read_bytes()
    require(sha256(raw).hexdigest() == digest, "capture changed")
    methods = ["initialize", "textDocument/didOpen", "textDocument/publishDiagnostics",
               "textDocument/didChange", "textDocument/publishDiagnostics"]
    frames = raw.splitlines()
    require(len(frames) == len(methods), "expected five saved messages")
    params = []
    for line, method in zip(frames, methods):
        frame = json.loads(line.decode(), object_pairs_hook=unique)
        require(frame["jsonrpc"] == "2.0" and frame["method"] == method
                and ("id" in frame) == (method == "initialize"), f"expected {method}")
        params.append(frame["params"])

    init, opened, first, changed, last = params
    root = init["rootUri"]
    doc = opened["textDocument"]
    uri = doc["uri"]
    require(re.fullmatch(r"file:///(?:[\w-][\w.-]*/)*[\w-][\w.-]*", root)
            and re.fullmatch(re.escape(root) + r"/src/[\w-]+\.miz", uri)
            and doc["languageId"] == "mizar", "expected one workspace source")
    updates = changed["contentChanges"]
    require(isinstance(updates, list) and len(updates) == 1 and set(updates[0]) == {"text"},
            "expected full buffer replacement")
    output = [f"root={root} uri={uri} (zero-based UTF-16)"]
    counts = []
    previous = -1
    snapshots = set()
    for index, (source, text, pub) in enumerate([
        (doc, doc["text"], first), (changed["textDocument"], updates[0]["text"], last)
    ]):
        version = source["version"]
        require(source["uri"] == pub["uri"] == uri and type(version) is int
                and previous < version < 2**31 and type(pub["version"]) is int
                and pub["version"] == version, "foreign or stale publication")
        previous = version
        require(isinstance(text, str), "missing source text")
        original = text.encode()
        if sources:
            require(Path(sources[index]).read_bytes() == original, f"source changed at v{version}")
        lines = [line.encode("utf-16-le") for line in re.split(r"\r\n?|\n", text)]
        rows = Counter()
        ids = set()
        snapshot = None
        require(isinstance(pub["diagnostics"], list), "missing diagnostic array")
        for row in pub["diagnostics"]:
            data = row["data"]
            require(set(row) == {"code", "severity", "range", "message", "data", "relatedInformation"}
                    and row["relatedInformation"] == [] and set(data) == {"snapshot", "id"}
                    and re.fullmatch(r"mizar-session-build-snapshot-v1:[0-9a-f]{64}", data["snapshot"]),
                    "unsupported row")
            require(snapshot is None or snapshot == data["snapshot"], "mixed snapshots")
            snapshot = data["snapshot"]
            handle = data["id"]
            require(type(handle) is int and 0 <= handle < 2**64 and handle not in ids,
                    "invalid or repeated handle")
            ids.add(handle)
            code, severity, message = row["code"], row["severity"], row["message"]
            require(re.fullmatch(r"[EWI][0-9]{4}", code) and type(severity) is int
                    and severity in (1, 2, 3) and isinstance(message, str) and message.strip(),
                    "invalid diagnostic")
            start, end = row["range"]["start"], row["range"]["end"]
            line, left, right = start["line"], start["character"], end["character"]
            require(all(type(n) is int and 0 <= n < 2**31 for n in (line, end["line"], left, right))
                    and line == end["line"] < len(lines) and left < right, "unsupported range")
            require(2 * right <= len(lines[line]), "range beyond line")
            excerpt = lines[line][2 * left:2 * right].decode("utf-16-le")
            rows[line, left, right, code, severity, message, excerpt] += 1
        require(snapshot is None or snapshot not in snapshots, "reused snapshot")
        snapshots.add(snapshot)
        output.append(f"v{version} sha256={sha256(original).hexdigest()} snapshot={snapshot or '(empty)'}")
        counts.append(rows)

    before, after = counts
    for key in sorted(before | after):
        line, left, right, code, severity, message, excerpt = key
        old, new = before[key], after[key]
        status = []
        if old and new:
            status.append("exact" if old == new == 1 else f"unresolved overlap={min(old, new)}")
        if old != new:
            status.append(f"removed={old - new}" if old > new else f"added={new - old}")
        output.append(f"{line}:{left}..{right} {code} severity={severity} {ascii(excerpt)} "
                      f"{ascii(message)} {old}->{new} {', '.join(status)}")
    if before - after and after - before:
        output.append("Correspondence between removed and added rows is unresolved.")
    print(*output, sep="\n")


if __name__ == "__main__":
    if len(sys.argv) not in (3, 5):
        sys.exit("usage: diagnostic_changes.py CAPTURE SHA256 [BEFORE.miz AFTER.miz]")
    try:
        compare(sys.argv[1], sys.argv[2], sys.argv[3:])
    except (OSError, ValueError, KeyError, TypeError) as error:
        sys.exit(f"comparison unavailable: {error}")
