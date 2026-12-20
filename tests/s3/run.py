"""python3 tests/s3/run.py /path/to/mizar-evo-formal /new/scratch/dir"""
import contextlib
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import shutil
import subprocess as sp
import sys

HERE = Path(__file__).resolve().parent
BASE = "cc91e16f3d1763c7cc6a31c94e0a48940d32efcd"
FORMAL = "38eacaa5c5b0d0e5cd90549d68f90f17acc6055d"
S2 = "8682a285aefabd64aff9c2d4c9080108366a5e30"
P = Path("tests/parsing/subsettrans")
MOD = "tests.parsing.subsettrans.terms"
STOP = "subset.source.unsupported_or_inconsistent"
FAIL = "kernel.theorem.unproved"


def archive(repo, revision, dest, *paths):
    dest.mkdir()
    with sp.Popen(["git", "-C", repo, "archive", revision, *paths], stdout=sp.PIPE) as src:
        sp.run(["tar", "-xC", dest], stdin=src.stdout, check=True)
        assert src.wait() == 0


def prepare(repo, work):
    processor, formal = work / "processor", work / "formal"
    archive(HERE.parents[1], BASE, processor, "Cargo.toml", "Cargo.lock", "crates", "tests")
    archive(repo, FORMAL, formal, "docs/pilot-115-stops.tsv", "formal", P)
    unit = work / "unit"
    (unit / "src").mkdir(parents=True)
    (unit / "src/lib.rs").touch()
    (unit / "Cargo.toml").write_text(
        '[package]\nname = "formal"\nversion = "0.1.0"\nedition = "2021"\n'
        '[package.metadata.mizar]\nedition = "2026"\n')
    sp.run(["cargo", "generate-lockfile", "--offline"], cwd=unit, check=True)
    # Reuse only the package hash and source inventory checks. No historical verdicts.
    with contextlib.chdir(formal):
        pilot = runpy.run_path(str(P / "comparison/pilot-115.py"))
        original = pilot["package"](work)
        pilot["inventory"]((original / "src" / P / "terms.miz").read_bytes())

    check_s2(repo, work)
    checker = processor / "crates/mizar-checker/src/source_sequent.rs"
    lines = checker.read_text().splitlines()

    def splice(match):
        lo, hi = map(int, match.groups())
        return "\n".join(lines[lo - 1:hi])

    extra = re.sub(r"^@(\d+)-(\d+)$", splice, (HERE / "collector.rs.in").read_text(), flags=re.M)
    with checker.open("a") as out:
        print("", extra, sep="\n", file=out)
    examples = processor / "crates/mizar-test/examples"
    examples.mkdir(exist_ok=True)
    shutil.copyfile(HERE / "probe.rs", examples / "s3.rs")
    build = ["cargo", "build", "--offline", "--locked", "-p", "mizar-test", "--example", "s3"]
    for crate in ("test", "driver", "doc", "codegen"):
        build.extend(["--config", f"profile.dev.package.mizar-{crate}.opt-level=0"])
    sp.run(build, cwd=processor, check=True)


def check_s2(repo, work):
    data = sp.check_output(["git", "-C", repo, "show", f"{S2}:docs/pilot-115-s2.tsv"], text=True)
    s2 = list(csv.DictReader(data.splitlines(), delimiter="\t"))
    table = selection(work)
    keyed = {r["start"]: r for r in s2 if r["first_194"] == "list"}
    assert len(s2) == 115 and len(keyed) == len(table) == 23
    src = (work / "integrated/src" / P / "terms.miz").read_bytes()
    for _, r in table:
        match = keyed[r["start"]]
        assert all(match[k] == r[k] for k in ("end", "root", "by_count"))
        assert match["at_194"] == r["observed_span"] and match["diagnostic_194"] == STOP
        assert hashlib.sha256(src[int(r["start"]):int(r["end"])]).hexdigest() == match["assertion_sha256"]


def probe(binary, package, module, starts):
    data = sp.check_output([binary, module, *map(str, starts)], cwd=package)
    rows = [json.loads(line) for line in data.splitlines()]
    assert [r["start"] for r in rows] == starts
    return rows


def selection(work):
    with (work / "formal/docs/pilot-115-stops.tsv").open() as f:
        table = list(csv.DictReader(f, delimiter="\t"))
    assert len(table) == 115
    groups = {"A": ["named"], "B": ["=", "<>"], "C": ["in"]}
    targets = [(group, r) for group, roots in groups.items() for r in table
               if r["outcome_or_stop"] == "list" and r["root"] in roots]
    assert [sum(k == group for k, _ in targets) for group in groups] == [19, 3, 1]
    return targets


def sites(work, binary):
    selected = selection(work)
    starts = [int(r["start"]) for _, r in selected]
    assert len(set(starts)) == 23 and starts[-1] == 31953
    package = work / "integrated"
    source = (package / "src" / P / "terms.miz").read_bytes()
    rows = probe(binary, package, MOD, starts)
    for (group, site), row in zip(selected, rows, strict=True):
        start, end = row["start"], row["end"]
        assert end == int(site["end"]) and source[start:end] == row["source"].encode()
        assert row["refs"] == 1245 and row["base"] == row["release"] == STOP
        assert len(row["source"].split("by ")[1].split(",")) == int(site["by_count"])
        row["case"] = f"{group}-{start}"
    return rows


def small_controls(work, binary):
    package = shutil.copytree(work / "unit", work / "small")
    producer = """definition let x, y be set; pred SameDef: same(x, y) means x = y; end;
theorem Exact: for x being set holds (same x, x) by SameDef;
theorem Implicit: for x being set holds x = x;
theorem Extra: for x being set holds x = x by SameDef;
"""
    client = """import .laws as L;
definition let t be set; algorithm point(t) -> set do
assert (same t, t){}; return t; end; end;
"""
    cases = {
        "exact": "Exact",
        "pair": "Exact, Extra",
        "reverse": "Extra, Exact",
        "duplicate": "Exact, Exact",
        "none": "",
        "uncited": "Extra",
        "uncited-twice": "Extra, Extra",
        "unknown": "Exact, Missing",
        "implicit-first": "Implicit, Exact",
        "implicit-last": "Exact, Implicit",
        "broken-first": "Extra, Exact",
        "broken-last": "Exact, Extra",
    }
    for key, labels in cases.items():
        laws = producer.replace("x = x by", "x <> x by") if key.startswith("broken") else producer
        (package / "src/laws.miz").write_text(laws)
        refs = " by L." + labels.replace(", ", ", L.") if labels else ""
        text = client.format(refs)
        (package / "src/hit.miz").write_text(text)
        row, = probe(binary, package, "hit", [text.index("assert ")])
        yield dict(row, case=key, producer_sha256=hashlib.sha256(laws.encode()).hexdigest())


def real_controls(work, binary):
    package = shutil.copytree(work / "integrated", work / "edited")
    terms = package / "src" / P / "terms.miz"
    src = terms.read_bytes()
    for group, at in [("A", 18263), ("B", 32665)]:
        stmt = src[at:src.index(b";", at)]
        first, second = stmt.split(b" by ")[1].split(b", ")
        for name, labels in [("reverse", [second, first]), ("duplicate", [first, second, first])]:
            start = at + stmt.index(first)
            terms.write_bytes(src[:start] + b", ".join(labels) + src[at + len(stmt):])
            row, = probe(binary, package, MOD, [at])
            yield dict(row, case=group + "-" + name)

    at = 31953
    write = b"row := pilot_open_row(g, a, t, p);"
    chosen = b"PilotChosenDef, PilotSerialDef"
    edits = {
        "reverse": (chosen, b"PilotSerialDef, PilotChosenDef"),
        "duplicate": (chosen, chosen + b", PilotChosenDef"),
        "head-only": (chosen, b"PilotChosenDef"),
        "no-head": (chosen, b"PilotSerialDef, PilotSerialDef"),
        "subject": (b"row in pilot_chosen", b"p in pilot_chosen"),
        "dest": (write, write.replace(b"row :=", b"p   :=")),
        "self": (b"  " + write, write.replace(b"t, p)", b"t, row)")),
        "reset": (b":: Separation is required", b"row := fol_zero; :: reset"),
    }
    for name, (old, new) in edits.items():
        assert src.count(old) == 1 and (src.index(old) >= at or len(new) == len(old))
        terms.write_bytes(src.replace(old, new))
        row, = probe(binary, package, MOD, [at])
        yield dict(row, case="C-" + name, terms_sha256=hashlib.sha256(terms.read_bytes()).hexdigest())


def verify(rows):
    cases = {r["case"]: r for r in rows}
    assert len(rows) == len(cases) == 47
    assert sum(len(r["names"]) for r in rows[:23]) == 87
    for r in rows[:23]:
        if "collection" not in r:
            assert r["prefix"] is None and r["kernel"] == FAIL
    for group, case in [("A-", "A-18263"), ("B-", "B-32665"), ("C-", "C-31953"), ("", "pair")]:
        pair, reverse, duplicate = (cases[k] for k in (case, group + "reverse", group + "duplicate"))
        assert pair["goal"] == reverse["goal"] and pair["steps"] == reverse["steps"]
        first, second = [s.split("=")[1] for s in pair["citations"]]
        assert [s.split("=")[1] for s in reverse["citations"]] == [second, first]
        slots = [s.split("=")[1] for s in duplicate["citations"]]
        assert slots == ([first, second, first] if group else [first, first])
    assert cases["exact"]["kernel"] is None and cases["exact"]["release"] is None
    assert cases["none"]["collection"] == STOP
    assert cases["unknown"]["collection"] == "references/name.unresolved: L.Missing"
    for side in ("first", "last"):
        assert cases["implicit-" + side]["collection"] == "checker.definition.citation"
        assert cases["broken-" + side]["prefix"] == FAIL
    for case in ("uncited", "uncited-twice"):
        assert cases[case]["prefix"] is None and cases[case]["kernel"] == FAIL
    assert cases["C-dest"]["collection"] == cases["C-subject"]["collection"] == STOP
    assert cases["C-no-head"]["collection"] == "membership/head"
    for case in ("C-31953", "C-self", "C-reset"):
        assert cases[case]["prefix"] is None and cases[case]["kernel"] == FAIL


def report(work, rows):
    raw = "".join(json.dumps(r, sort_keys=True) + "\n" for r in rows)
    (work / "raw.jsonl").write_text(raw)
    verify(rows)
    fields = ["case", "start", "end", "base_collect", "base_release", "collect",
              "prefix", "assertion", "occurrences", "trace_sha256"]
    lines = ["\t".join(fields)]
    for r in rows:
        prefix = r.get("prefix", "-")
        outcome = "-" if prefix else (r["kernel"] or "ok")
        fields = [r["case"], r["start"], r["end"], r["base"] or "ok", r["release"] or "ok",
                  r.get("collection", "ok"), prefix or str(r["prefix_len"]), outcome,
                  " ".join(r.get("citations", r.get("names", []))) or "-",
                  hashlib.sha256(json.dumps(r, sort_keys=True).encode()).hexdigest()]
        lines.append("\t".join(map(str, fields)))
    result = "\n".join(lines) + "\n"
    (work / "results.tsv").write_text(result)
    assert result == (HERE / "results.tsv").read_text(), "inspect scratch results.tsv"


def main(repo, work):
    work.mkdir()
    os.environ.update(CARGO_BUILD_JOBS="4", CARGO_INCREMENTAL="0", CARGO_PROFILE_DEV_DEBUG="0",
                      CARGO_PROFILE_DEV_OPT_LEVEL="1", CARGO_TARGET_DIR=str(work / "target"), LC_ALL="C")
    prepare(repo, work)
    binary = work / "target/debug/examples/s3"
    rows = sites(work, binary)
    rows.extend(small_controls(work, binary))
    rows.extend(real_controls(work, binary))
    report(work, rows)
    print(f"23 S3 sites and {len(rows) - 23} controls matched in {work}")


if __name__ == "__main__":
    if sys.flags.optimize or len(sys.argv) != 3:
        sys.exit(__doc__ + " (requires assertions enabled)")
    main(*(Path(p).resolve() for p in sys.argv[1:]))
