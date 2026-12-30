"""Read one trusted, captured references exchange. See README.md for inputs."""

import json
import re
import sys
from urllib.parse import unquote_to_bytes


def require(condition):
    if not condition:
        raise ValueError


def unique(pairs):
    obj = dict(pairs)
    require(len(obj) == len(pairs))
    return obj


def file_uri(item):
    uri = item["uri"]
    require(isinstance(uri, str) and re.match(r"file://(?ai:localhost)?/", uri) and uri.endswith(".miz"))
    require(not re.search(r"[?#]|%(?![0-9a-fA-F]{2})", uri))
    unquote_to_bytes(uri).decode("utf-8")  # Validate escapes without changing the grouping key.
    return uri


def snapshot(items):
    require(isinstance(items, list))
    documents = {}
    for item in items:
        uri = file_uri(item)
        version, text = item["version"], item["text"]
        require(uri not in documents and item["languageId"] == "mizar")
        require(type(version) is int and 0 <= version < 2**31 and isinstance(text, str))
        documents[uri] = version, text
    return documents


def position(point, lines):
    row, column = point["line"], point["character"]
    require(all(type(n) is int and 0 <= n < 2**31 for n in (row, column)))
    if lines is not None:
        require(row < len(lines))
        line = lines[row]
        require(2 * column <= len(line))
        # A UTF-16 position cannot split a surrogate pair.
        if 2 * column < len(line):
            require(not 0xDC <= line[2 * column + 1] <= 0xDF)
    return row, column


try:
    selected = int(sys.argv[1]) if len(sys.argv) == 2 else None
    require(len(sys.argv) <= 2 and (selected is None or selected > 0))
    issued, request, reply, current = json.load(sys.stdin, object_pairs_hook=unique)
    require(request["jsonrpc"] == reply["jsonrpc"] == "2.0")
    require(request["method"] == "textDocument/references" and set(reply) == {"jsonrpc", "id", "result"})
    require("result" not in request and "error" not in request)
    request_id = request["id"]
    require(isinstance(request_id, str) or (type(request_id) is int and -(2**31) <= request_id < 2**31))
    require(type(request_id) is type(reply["id"]) and request_id == reply["id"])
    params = request["params"]
    require(params["context"]["includeDeclaration"] is False and set(params["textDocument"]) == {"uri"})
    documents = snapshot(issued)
    if documents != snapshot(current) or reply["result"] is None:
        sys.exit("References stale or unavailable.")
    sources = {
        uri: [line.encode("utf-16-le") for line in re.split(r"\r\n?|\n", text)]
        for uri, (_, text) in documents.items()
    }
    position(params["position"], sources[file_uri(params["textDocument"])])

    # Validate the complete result before showing even a single selection.
    uses = reply["result"]
    require(isinstance(uses, list))
    groups = {}
    for use in uses:
        require(set(use) == {"uri", "range"})
        uri = file_uri(use)
        start, end = (position(use["range"][key], sources.get(uri)) for key in ("start", "end"))
        spans = groups.setdefault(uri, set())
        require(start < end and (start, end) not in spans)
        spans.add((start, end))
    require(selected is None or selected <= len(uses))
except (KeyError, TypeError, ValueError):
    sys.exit("Invalid references capture or selection.")

if not uses:
    print("No uses.")
number = 0
for uri, spans in groups.items():
    lines = sources.get(uri)
    if selected is None or number < selected <= number + len(spans):
        print(json.dumps(uri), f"v{documents[uri][0]}" if lines else "unopened (locations only)")
    for (row, column), (last, stop) in sorted(spans):
        number += 1
        if selected is not None and number != selected:
            continue
        print(f"  {number}/{len(uses)} [{row}:{column}, {last}:{stop})")
        if lines:
            hit_end = last if stop else last - 1
            for i in range(max(0, row - 1), min(len(lines), hit_end + 2)):
                mark = ">" if row <= i <= hit_end else " "
                print(f"  {mark} {i}", json.dumps(lines[i].decode("utf-16-le")))
