"""Read one saved Cove diagnostic locally with Python 3.9+.

    python3 examples/explain_diagnostic.py 12 1

Choose version and one-based publication row (12 1, 12 2 or 13 1).
Only the selected #461 pair is read. Its digest pins the saved records.
No live file is checked and no URI is opened. Keep the output local.

To recover the excerpt, JSON-decode the numbered strings, concatenate
without separators and encode as UTF-8. Slice those bytes at the reported
local bounds. Tabs, combining marks and original line breaks count literally.

Check the saved selections with python3 -B -m doctest examples/explain_diagnostic.py

>>> saved = explain(12, 1)
>>> 'before "definition"' in saved and '[1:25, 1:35)  [42, 52)' in saved
True
>>> 'at "export"' in explain(12, 2)
True
>>> 'before "theorem"' in explain(13, 1)
True
"""

from hashlib import sha256
import json
from pathlib import Path
import re
import sys


# Byte offset, length and SHA-256 of the source and publication records
# in cove.jsonl at 600adbb32. Never load the other buffer or initialization.
PAIRS = {
    12: (287, 1103, "8176350c562efe6a399c39fdd67fcf9166776983d8c1fb6679e56c3f5c1ffd4a"),
    13: (1390, 753, "825098e33f5171e886b669ed8541dda10d5e556ec10bc3f2e99287524394cd51"),
}
CONTEXT = 16


def select(version, row):
    offset, size, digest = PAIRS[version]
    with Path(__file__).with_name("cove.jsonl").open("rb", buffering=0) as stream:
        stream.seek(offset)
        pair = stream.read(size)
    if sha256(pair).hexdigest() != digest or row < 1:
        raise ValueError
    source, publication = (json.loads(line)["params"] for line in pair.splitlines())
    doc = source["textDocument"]
    if (doc["uri"] != publication["uri"] or doc["version"] != version
            or publication["version"] != version):
        raise ValueError
    text = doc["text"] if version == 12 else source["contentChanges"][0]["text"]
    return text, publication["diagnostics"][row - 1]


def excerpt(text, start, end):
    r"""Test range arithmetic on the original text, apart from published spans.

    >>> text, _ = select(12, 1)
    >>> focus, view = excerpt(text, (1, 19), (3, 17))
    >>> focus.startswith("\u0301") and focus.endswith("🐟") and "[35, 90)" in view
    True
    >>> pieces = [json.loads(s[s.index('"'):]) for s in view.splitlines() if s.startswith("Line ")]
    >>> "".join(pieces).encode()[16:71] == focus.encode() == text.encode()[35:90]
    True
    >>> excerpt(text, (1, 40), (2, 0))[0]
    '\r\n'
    >>> excerpt(text, (1, 17), (2, 0))  # inside a surrogate pair
    Traceback (most recent call last):
    ...
    KeyError: (1, 17)
    """
    raw = text.encode("utf-8")
    line = column = byte = 0
    positions = {0: (0, 0)}
    for token in re.findall(r"\r\n|[\s\S]", text):
        byte += len(token.encode("utf-8"))
        if token in ("\r", "\n", "\r\n"):
            line, column = line + 1, 0
        else:
            column += 2 if ord(token) > 0xFFFF else 1
        positions[byte] = (line, column)

    offsets = {pos: byte for byte, pos in positions.items()}
    left, right = offsets[start], offsets[end]
    # A position before the stripped BOM cannot round-trip through Session.
    if left > right or (left == 0 and text.startswith("\ufeff")):
        raise ValueError
    first = min(b for b in positions if b >= left - CONTEXT)
    last = max(b for b in positions if b <= right + CONTEXT)

    def bounds(a, b):
        (i, x), (j, y) = positions[a], positions[b]
        return f"[{i}:{x}, {j}:{y})  [{a}, {b})"

    result = [
        "Numbered lines are 1-based. Both ranges are zero-based and half-open.",
        "LSP line:UTF-16 column, then original UTF-8 bytes",
        f"Focus    {bounds(left, right)}  excerpt bytes [{left - first}, {right - first})",
        f"Excerpt  {bounds(first, last)}  context limit {CONTEXT} bytes per side",
        f"Omitted original bytes [0, {first}) and [{last}, {len(raw)})",
    ]
    # Include each terminator in the preceding string, even at an exclusive end.
    a = first
    for b, (_, col) in positions.items():
        if a < b <= last and (col == 0 or b == last):
            piece = json.dumps(raw[a:b].decode("utf-8"), ensure_ascii=False)
            result.append(f"Line {positions[a][0] + 1}  {bounds(a, b)}  {piece}")
            a = b
    return raw[left:right].decode("utf-8"), "\n".join(result)


def explain(version, row):
    text, diagnostic = select(version, row)
    start, end = (
        (p["line"], p["character"])
        for p in (diagnostic["range"]["start"], diagnostic["range"]["end"])
    )
    focus, view = excerpt(text, start, end)
    token = json.dumps(focus, ensure_ascii=False)
    meaning = {
        "E0041": f"The parser was still expecting a semicolon before {token}.",
        "E0051": f"The parser could not start a top-level item at {token}.",
    }[diagnostic["code"]]
    return (
        f"Cove v{version} row {row}  {diagnostic['code']}  {diagnostic['message']}\n"
        f"{meaning}\n{view}"
    )


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit("usage: explain_diagnostic.py VERSION ROW")
    try:
        output = explain(int(sys.argv[1]), int(sys.argv[2]))
        sys.stdout.buffer.write((output + "\n").encode("utf-8"))
    except (OSError, ValueError, KeyError, IndexError):
        sys.exit("HOLD: saved diagnostic, original text or exact range unavailable")
