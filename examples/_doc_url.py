"""Classify an HTMLParser href without opening its destination."""

import re
from urllib.parse import quote, unquote


def classify_url(href, ids, *, nested):
    """Return a link status and, only for sources, (use_export_root, parts)."""
    if not href or re.search(r"[\s\\\x00-\x1f\x7f]", href):
        return "broken", None
    if re.match(r"(?:(?:https?:)?//[^/?#]+|mailto:[^?#]+)", href, re.I):
        return "external (unopened)", None

    path, marker, fragment = href.partition("#")
    if marker and (path not in ("", "index.html", "./index.html") or not fragment):
        return "broken", None
    # Only the one-level Doc directory can step up to the export root.
    parent = nested and path.startswith("../")
    relative = path[3:] if parent else path
    encoded = fragment if marker else relative
    try:
        decoded = unquote(encoded, errors="strict")
        if quote(decoded, safe="" if marker else "/") != encoded:
            return "broken", None
    except UnicodeError:
        return "broken", None

    if marker:
        count = ids.get(decoded, 0)
        if not count:
            return "broken", None
        if count != 1 or (decoded != fragment and ids.get(fragment)):
            return "ambiguous", None
        return "unique page target", None

    parts = decoded.split("/")
    # A dependency root can contain dot-prefixed directories above src/.
    source = decoded.rpartition("/src/")[2] if parent else decoded
    if (not decoded.endswith(".miz")
            or any(part in ("", ".", "..") for part in parts)
            or any(part.startswith(".") for part in source.split("/"))
            or re.search(r"[\\:%\x00-\x1f\x7f]", decoded)):
        return "broken", None
    return "source required", (parent, parts)
