"""Inspect one saved Doc source index before sharing it (Python 3.9+).

    python3 -I examples/inspect_doc_export.py < index.html

Numbers count each tag from one, including #465's anchor numbering. Check
link syntax for a one-level Doc directory without probing any destination.
Source mentions in text or attributes do not imply a working link. Inspect
expandable text too, without rendering CSS or executing scripts. These are
heuristics for generated HTML, not a guarantee of secrecy or portability.
"""

from collections import Counter
from html import unescape
from html.parser import HTMLParser
import re
import sys
from urllib.parse import quote, unquote


# Only fixed vocabulary and occurrence numbers may reach the report.
TAGS = set("""
    html head title body main section nav h1 h2 h3 p ul ol li dl dt dd div
    blockquote details summary pre code a span strong em img meta br
""".split())
ATTRS = {"href", "src", "id", "title", "alt", "aria-label", "class"}
VOID = set("area base br col embed hr img input link meta param source track wbr".split())
LOCAL = re.compile(r"(?i)\bfile:/|(?<![\w./:<])/(?!/)\S|\b[a-z]:[/\\]|\\\\\S")
ENV = re.compile(
    r"(?ix)\b(?:localhost|127\.0\.0\.1)\b|[\w.-]+@[\w.-]+"
    r"|\b[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}\b"
    r"|(?:\b|_)(?:user(?:name)?|host(?:name)?|machine|workspace|runner|session|"
    r"build|job|run|env(?:ironment)?)(?:[-_ ]?(?:id|name))?\s*[:=]\s*\S"
)


def destination(href, ids):
    if not href or re.search(r"[\s\\\x00-\x1f\x7f]", href):
        return "broken"
    if re.match(r"(?:(?:https?:)?//[^/?#]+|mailto:[^?#]+)", href, re.I):
        return "external (unopened)"
    path, marker, fragment = href.partition("#")
    if marker:
        target = unquote(fragment, errors="strict")
        if (path not in ("", "index.html", "./index.html") or not target
                or quote(target, safe="") != fragment or not ids[target]):
            return "broken"
        if ids[target] != 1 or (target != fragment and ids[fragment]):
            return "ambiguous"
        return "same-page fragment, unique page target"

    relative = path.removeprefix("../")
    decoded = unquote(relative, errors="strict")
    source = decoded.rpartition("/src/")[2] if path.startswith("../") else decoded
    if (quote(decoded) != relative or not decoded.endswith(".miz")
            or any(part in ("", ".", "..") for part in decoded.split("/"))
            or any(part.startswith(".") for part in source.split("/"))
            or re.search(r"[\\:%\x00-\x1f\x7f]", decoded)):
        return "broken"
    return "relative link, source required"


def inspect_value(where, value, key=""):
    # HTMLParser already decodes attributes. Only URLs also use percent encoding.
    if key in ("href", "src"):
        value = unquote(value)
    if key != "href" and re.search(r"(?i)\.miz\b", value):
        print(where, "source mention")
    if LOCAL.search(value):
        print(where, "local absolute location candidate")
    if ENV.search(value) or (key and ENV.search(f"{key}={value}")):
        print(where, "environment identifier candidate")


class Index(HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=False)
        self.ids = Counter()
        self.counts = Counter()
        self.stack = []
        self.links = []
        self.text = []

    def flush_text(self):
        if self.text and self.stack and not self.stack[-1][2]:
            where = self.stack[-1][1] + " text"
            raw = "".join(self.text)
            value = unescape(raw)
            if value != raw:
                print(where, "HTML escaping")
            inspect_value(where, value)
        self.text.clear()

    def handle_data(self, data):
        self.text.append(data)

    def handle_entityref(self, name):
        self.text.append(f"&{name};")

    def handle_charref(self, name):
        self.text.append(f"&#{name};")

    def handle_starttag(self, tag, attrs):
        self.flush_text()
        fields = dict(attrs)
        if tag in ("base", "template") or len(fields) != len(attrs):
            raise ValueError
        name = tag if tag in TAGS else "element"
        self.counts[name] += 1
        element = f"{name}[{self.counts[name]}]"
        if fields.get("id"):
            self.ids[fields["id"]] += 1
        if tag == "a":
            self.links.append((element, fields.get("href") or ""))
        if tag not in VOID:
            hidden = tag in ("head", "script", "style", "title") or "hidden" in fields
            if self.stack:
                hidden |= self.stack[-1][2]
            self.stack.append((tag, element, hidden))
        raw = self.get_starttag_text()
        if unescape(raw) != raw:
            print(element, "attribute HTML escaping")
        for number, (key, value) in enumerate(attrs, 1):
            label = key if key in ATTRS else f"attribute[{number}]"
            inspect_value(f"{element} @{label}", value or "", key)

    def handle_endtag(self, tag):
        self.flush_text()
        if tag not in VOID:
            if not self.stack or self.stack.pop()[0] != tag:
                raise ValueError


if __name__ == "__main__":
    try:
        page = Index()
        page.feed(sys.stdin.buffer.read().decode("utf-8"))
        page.close()
        if page.stack or not page.links:
            raise ValueError
        for element, href in page.links:
            try:
                result = destination(href, page.ids)
            except UnicodeError:
                result = "broken"
            print(element, "@href", result)
    except (AssertionError, ValueError, OSError):
        sys.exit("HOLD - unsupported or unreadable source index")
