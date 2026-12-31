"""Browse the saved α49 cross-check page without its sources (Python 3.9+).

Internal check only. A normal checkout lacks the author's exact HTML page.
Its SHA-256 is fixed. Of 18 source links, 10 have explicit same-page
alternatives and eight remain on HOLD.

    python3 -I examples/doc_navigation.py < index.html

Use the one-based link numbers from #465. Append a listed fragment to
index.html or read the public heading below. All alternatives refer only
to this exact page. File links cannot establish external declaration identity.
"""

from hashlib import sha256
from html.parser import HTMLParser
import re
import sys
from xml.etree.ElementTree import TreeBuilder


def require(condition):
    if not condition:
        sys.exit("HOLD — expected the exact saved cross-check page and its unique links")


class Page(HTMLParser):
    def __init__(self):
        super().__init__()
        self.tree = TreeBuilder()

    def handle_starttag(self, tag, attrs):
        self.tree.start(tag, dict(attrs))
        if tag in ("meta", "br"):
            self.tree.end(tag)

    def handle_endtag(self, tag):
        self.tree.end(tag)

    def handle_data(self, data):
        self.tree.data(data)


# Manifest pinned in c55e5b036. Even a retarget to another valid id must fail.
digest = "ee5d742c8b29ea6529ba154a8ca7ef0811b0ff3f044e77ab4fb50ef3ecceef27"
raw = sys.stdin.buffer.read(12213 + 1)
require(sha256(raw).hexdigest() == digest)
parser = Page()
parser.feed(raw.decode())
parser.close()
page = parser.tree.close()

# Only these two #465 classes occur here. Never probe a relative path.
targets = {}
for node in page.iterfind(".//*[@id]"):
    fragment = "#" + node.attrib["id"]
    require(fragment not in targets)
    targets[fragment] = node
sources = {}
for number, link in enumerate(page.iter("a"), 1):
    href = link.attrib["href"]
    if href in targets:
        continue
    require(re.fullmatch(r"\.\./[a-z]+/src/[a-z]+\.miz", href))
    sources[link] = number

# Follow both links of each file-guide row and the round trip to the index.
# Only the direct import paragraph belongs to the enclosing declaration.
details = {}
alternatives = {}
entries = page.findall("ul/li/a[@id]")
for item in page.findall('nav[@aria-label="Declarations by source file"]/details/ol/li'):
    declaration, position = item.findall("a")
    fragment = declaration.attrib["href"]
    location = position.attrib["href"]
    row = targets[fragment]
    require(row.tag == "div" and row.findall("details") == [targets[location]])
    index = targets[row.find("nav/a").attrib["href"]]
    require(index in entries and index.get("href") == fragment)
    source, = row.findall("p/a")
    require(source in sources and fragment not in details)
    details[fragment] = (location, targets[location].findtext("pre/code"))
    alternatives[source] = fragment

# Each preview on this page has one link and its own single explicit
# declaration reference. A preview can point outside its enclosing row.
for parent in page.iter():
    for i, child in enumerate(parent):
        if child.tag != "blockquote":
            continue
        reference = parent[i + 1]
        require(reference.get("aria-label") == "Comment references")
        source, = child.findall(".//a")
        target, = reference.findall("ul/li/a")
        fragment = target.attrib["href"]
        require(source in sources and fragment in details)
        alternatives[source] = fragment

require((len(sources), len(details), len(alternatives)) == (18, 4, 10))
print(f"index.html SHA-256 {digest}")
print("Source required · link number and label → same-page alternative")
for link, number in sources.items():
    kind = "comment" if link.find("code") is not None else "import"
    label = "".join(link.itertext())
    print(f"{number:2}  {kind}  {label} → {alternatives.get(link, 'HOLD (no explicit binding)')}")
print("\nDeclaration details on this page only")
for group in page.findall('nav[@aria-label="External declarations"]/details'):
    print(group.findtext("summary"))
    for link in group.findall("ul/li/a"):
        fragment = link.attrib["href"]
        location, heading = details[fragment]
        print(f"  {fragment}  {location}  {heading}")
print("HOLD — original file existence and identity remain unconfirmed.")
