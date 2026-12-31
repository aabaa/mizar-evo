"""Inspect links in a static copy of a Mizar source index (Linux, Python 3.9+).

    python3 examples/inspect_doc_link.py /tmp/export docs --list
    python3 examples/inspect_doc_link.py /tmp/export docs --expect 7 '#source-3'
    python3 examples/inspect_doc_link.py /tmp/export docs --expect 9 ../src/set.miz

Omit docs if index.html is at the export root. List numbers count <a> tags
from 1 in file order. The list describes observed destinations only. To
detect a retarget, supply the occurrence and exact href independently, e.g.
from a retained copy before relocation. Compare after HTML attribute parsing,
before URL decoding. Numbers and source-N ids are local to this page.
Broken or ambiguous links and failed expectations give exit status 1.

Only index.html is read. A source link requires separate original text even
if a file is present. External references stay unopened. No declaration
identity is available from HTML. This example accepts no mapping files.
A join would require a private record from the same rendering invocation
binding the output hash and fragment to the full target, declaration range
and coordinates, original source identity, raw hash and conversion evidence.
"""

import argparse
from collections import Counter
from contextlib import contextmanager
from html.parser import HTMLParser
import os
from pathlib import Path
import re
from runpy import run_path
import stat
import sys

# Load the fixed sibling even under python3 -I.
try:
    classify_url = run_path(str(Path(__file__).resolve().with_name("_doc_url.py")))["classify_url"]
except OSError:
    sys.exit("Doc link inspection failed: unavailable URL helper")


@contextmanager
def directory(parts, parent=None):
    flags = os.O_PATH | os.O_DIRECTORY | os.O_NOFOLLOW
    fd = os.open(".", flags, dir_fd=parent)
    try:
        for part in parts:
            child = os.open(part, flags, dir_fd=fd)
            os.close(fd)
            fd = child
        yield fd
    finally:
        os.close(fd)


class Index(HTMLParser):
    def __init__(self):
        super().__init__()
        self.ids = Counter()
        self.links = []

    def handle_starttag(self, tag, attrs):
        fields = dict(attrs)
        if tag in ("base", "template") or len(fields) != len(attrs):
            raise ValueError("unexpected base, template or duplicate attribute")
        if fields.get("id"):
            self.ids[fields["id"]] += 1
        if tag == "a":
            self.links.append(fields.get("href") or "")


def classify(href, ids, root, docs, nested):
    result, source = classify_url(href, ids, nested=nested)
    if source is None:
        return result
    parent, parts = source
    try:
        with directory(parts[:-1], root if parent else docs) as fd:
            info = os.stat(parts[-1], dir_fd=fd, follow_symlinks=False)
            if not stat.S_ISREG(info.st_mode):
                return "broken"
    except FileNotFoundError:
        pass  # A portable page need not come with any source files.
    return result


def inspect(args):
    if args.doc_dir is not None and not re.fullmatch(r"[a-zA-Z0-9_-]+", args.doc_dir):
        raise ValueError("expected one Doc directory name")
    prefix = [args.doc_dir] if args.doc_dir else []
    with directory(args.export.parts) as root, directory(prefix, root) as docs:
        page = Index()
        info = os.stat("index.html", dir_fd=docs, follow_symlinks=False)
        if not stat.S_ISREG(info.st_mode):
            raise ValueError("expected a regular index")
        flags = os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK
        with os.fdopen(os.open("index.html", flags, dir_fd=docs), encoding="utf-8") as index:
            if not os.path.samestat(info, os.fstat(index.fileno())):
                raise ValueError("index changed while opening")
            page.feed(index.read())
            page.close()
        if not page.links:
            raise ValueError("no links")
        links = enumerate(page.links, 1)
        if args.expect:
            number, expected = args.expect
            position = int(number)
            if not 1 <= position <= len(page.links):
                raise ValueError("missing link occurrence")
            href = page.links[position - 1]
            if href != expected:
                raise ValueError("unexpected destination")
            links = [(position, href)]

        print("Link inspection only. Declaration identity unavailable.")
        failed = False
        for number, href in links:
            try:
                result = classify(href, page.ids, root, docs, bool(prefix))
            except (OSError, UnicodeError):
                result = "broken"
            failed |= result in ("broken", "ambiguous")
            print(f"{number}  {result}  {href!a}")
        return int(failed)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("export", type=Path)
    parser.add_argument("doc_dir", nargs="?")
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--list", action="store_true")
    mode.add_argument("--expect", nargs=2, metavar=("NUMBER", "HREF"))
    arguments = parser.parse_args()
    try:
        sys.exit(inspect(arguments))
    except (OSError, ValueError) as error:
        sys.exit(f"Doc link inspection failed: {error}")
