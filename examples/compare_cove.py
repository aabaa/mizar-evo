"""Compare two explicitly chosen diagnostic ranges in the saved Cove session.

From the repository root, give VERSION ROW twice, once per publication.
Rows start at 1. Either order works. Python 3.9+ needs no packages.

    python3 -I -B examples/compare_cove.py 12 1 13 1 < examples/cove.jsonl
    python3 -I -B examples/compare_cove.py 12 2 13 1 < examples/cove.jsonl

The first pair selects "definition" and "theorem" despite the repeated
code and ID. The second selects "export" and "theorem". Positions compare
both half-open UTF-16 endpoints. Selected text compares exact original
slices, including any line endings. Only the positions differ when the
slices match at different ranges. Neither comparison establishes diagnostic
identity, an edit or recovery. Unknown (exit 1) gives no partial context.
Quoted source uses JSON escapes to keep tabs, the BOM and EOLs visible.
Byte offsets start at zero. Loaded bytes and scalar columns exclude the
leading BOM and count CRLF as LF. Raw bytes and UTF-16 use the full buffer.

Only the original five JSONL bodies from #461 are accepted. The fixed digest
binds the publication order, versions, URIs, snapshots and full buffers.
It checks byte equality with that example, not live editor state.
"""

import hashlib
import json
import re
import sys


COVE_SHA256 = "618ca0257b205c41b181a5bdb93c65abfe974ad364978c85c00dfdf7884e5c2b"


def project(text, start, end):
    # Keep terminators in excerpts and the empty last line after a final break.
    starts = [0] + [m.end() for m in re.finditer(r"\r\n|[\r\n]", text)]
    lines = [text[a:b] for a, b in zip(starts, starts[1:] + [len(text)])]

    def endpoint(position):
        line, column = position
        if not (0 <= line < len(lines) and 0 <= column <= 2**31 - 1):
            raise ValueError
        content = lines[line].rstrip("\r\n").encode("utf-16-le")
        if 2 * column > len(content):
            raise ValueError
        # Strict decoding rejects a cut between surrogate halves.
        index = starts[line] + len(content[:2 * column].decode("utf-16-le"))
        if index == 0 and text.startswith("\ufeff"):
            raise ValueError  # Loaded offset zero maps after the leading BOM.
        raw = text[:index]
        loaded = raw.removeprefix("\ufeff").replace("\r\n", "\n")
        parts = loaded.split("\n")
        scalar = f"{len(parts)}:{len(parts[-1]) + 1}"
        return index, len(raw.encode()), len(loaded.encode()), scalar

    if start > end:
        raise ValueError
    left, raw_start, loaded_start, first = endpoint(start)
    right, raw_end, loaded_end, last = endpoint(end)
    selected = text[left:right]
    context = [
        f"UTF-16 (0-based) {start[0]}:{start[1]}..{end[0]}:{end[1]}",
        f"raw bytes {raw_start}..{raw_end}  loaded bytes {loaded_start}..{loaded_end}",
        f"scalar (1-based) {first}..{last}",
        f"selected {json.dumps(selected)}",
    ]
    # A later end at column zero is already the following context line.
    through = end[0] if end[0] > start[0] and end[1] == 0 else end[0] + 1
    for n in range(max(0, start[0] - 1), min(len(lines), through + 1)):
        context.append(f"LSP {n} {json.dumps(lines[n])}")
    return selected, context


def difference(left, right):
    left_span, left_text = left
    right_span, right_text = right
    if left_text != right_text:
        if left_span != right_span:
            return "positions and selected text differ"
        return "selected text differs at equal positions"
    if left_span != right_span:
        return "only positions differ (equal selected text)"
    return "positions and selected text equal"


def compare(capture, choices):
    if not capture or hashlib.sha256(capture).hexdigest() != COVE_SHA256:
        raise ValueError
    _, opened, first, changed, second = [
        json.loads(line)["params"] for line in capture.splitlines()
    ]
    # Pair each publication with its own full text before either lookup.
    rows = {
        (str(publication["version"]), str(row)): (text, diagnostic)
        for text, publication in (
            (opened["textDocument"]["text"], first),
            (changed["contentChanges"][0]["text"], second),
        )
        for row, diagnostic in enumerate(publication["diagnostics"], 1)
    }
    v1, r1, v2, r2 = choices
    if v1 == v2:
        raise ValueError
    report = []
    selections = []
    for version, row in ((v1, r1), (v2, r2)):
        text, diagnostic = rows[version, row]
        span = diagnostic["range"]
        start = (span["start"]["line"], span["start"]["character"])
        end = (span["end"]["line"], span["end"]["character"])
        selected, context = project(text, start, end)
        selections.append(((start, end), selected))
        report.append(f"saved v{version} row {row} {diagnostic['code']}")
        report.extend(context)
    report.append(difference(*selections))
    return "\n".join(report)


if __name__ == "__main__":
    try:
        if len(sys.argv) != 5 or sys.stdin is None or sys.stdin.isatty():
            raise ValueError
        # Read one byte past the saved length to reject trailing input.
        print(compare(sys.stdin.buffer.read(2143 + 1), sys.argv[1:]))
    except (KeyError, ValueError, OSError, KeyboardInterrupt):
        sys.exit("unknown")
