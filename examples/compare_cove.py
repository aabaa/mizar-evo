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
from pathlib import Path
from runpy import run_path
import sys


# Isolated Python (-I) omits the script directory from the import path.
original_range = run_path(
    str(Path(__file__).resolve().with_name("_cove_coordinates.py"))
)["original_range"]

COVE_SHA256 = "618ca0257b205c41b181a5bdb93c65abfe974ad364978c85c00dfdf7884e5c2b"


def project(text, start, end):
    if start[1] > 2**31 - 1 or end[1] > 2**31 - 1:
        raise ValueError
    try:
        raw, positions, raw_start, raw_end = original_range(text, start, end)
    except KeyError:
        raise ValueError from None

    # Keep terminators in excerpts and the empty last line after a final break.
    starts = [b for b, (_, column) in positions.items() if column == 0]
    lines = [raw[a:b].decode() for a, b in zip(starts, starts[1:] + [len(raw)])]

    def loaded_endpoint(offset):
        loaded = raw[:offset].decode().removeprefix("\ufeff").replace("\r\n", "\n")
        parts = loaded.split("\n")
        scalar = f"{len(parts)}:{len(parts[-1]) + 1}"
        return len(loaded.encode()), scalar

    loaded_start, first = loaded_endpoint(raw_start)
    loaded_end, last = loaded_endpoint(raw_end)
    selected = raw[raw_start:raw_end].decode()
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
