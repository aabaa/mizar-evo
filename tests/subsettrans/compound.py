"""S4 comparison. Run from mizar-evo with the Formal repo and a NEW scratch path."""
import csv
import hashlib
import os
from pathlib import Path
import re
import runpy
import shutil
import subprocess
import sys

HERE = Path(__file__).resolve().parent
BASE = "cc91e16f3d1763c7cc6a31c94e0a48940d32efcd"
FORMAL = "38eacaa5c5b0d0e5cd90549d68f90f17acc6055d"
STOP = "subset.source.unsupported_or_inconsistent"
UNPROVED = 'release Err("kernel.theorem.unproved")'
P = Path("tests/parsing/subsettrans")


def prepare(work, formal):
    work.mkdir()
    for repo, sha, name in [(Path.cwd(), BASE, "processor"), (formal, FORMAL, "formal")]:
        dest = work / name
        dest.mkdir()
        data = subprocess.check_output(["git", "archive", sha], cwd=repo)
        subprocess.run(["tar", "-xf", "-"], input=data, cwd=dest, check=True)

    os.chdir(work / "formal")
    unit = work / "unit"
    (unit / "src").mkdir(parents=True)
    (unit / "src/lib.rs").touch()
    launcher = (P / "proof-checks.sh").read_text()
    manifest = launcher.split('cat > "$W/unit/Cargo.toml" <<\'TOML\'\n')[1].split('TOML\n')[0]
    (unit / "Cargo.toml").write_text(manifest)
    subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=unit, check=True)

    probe = work / "probe"
    probe.mkdir()
    shutil.copy(work / "processor/Cargo.lock", probe)
    deps = "build checker frontend proof resolve session kernel syntax"
    (probe / "Cargo.toml").write_text(
        '[package]\nname="proof-probe"\nversion="0.0.0"\nedition="2024"\n'
        '[[bin]]\nname="application"\npath="application.rs"\n[dependencies]\n'
        + "".join(f'mizar-{d} = {{ path = "../processor/crates/mizar-{d}" }}\n'
                  for d in deps.split()))
    loader = (P / "imports.rs").read_text().split("    let refs =")[0]
    loader = loader.replace("use mizar_checker::source_sequent::check_module_references;\n", "")
    (probe / "application.rs").write_text(loader + """
    use mizar_checker::source_sequent::check_assertion_instance;
    use mizar_proof::{policy::VerifierPolicy, status};
    use mizar_session::SourceAnchor;
    use mizar_syntax::SurfaceNodeKind;

    let (source, _) = graph.source(&entry).ok_or("missing entry")?;
    for at in std::env::args().skip(2) {
        let start: usize = at.parse().unwrap();
        let mut sites = source.arena().iter().filter_map(|(id, node)| {
            let SourceAnchor::Range(span) = node.origin().anchor() else { return None };
            (node.kind() == &SurfaceNodeKind::AssertStatement && span.start == start)
                .then_some((id, span.end))
        });
        let (site, end) = sites.next().ok_or("missing site")?;
        assert!(sites.next().is_none());
        println!("site {start} {end}");
        match check_assertion_instance(&graph, site) {
            Err(reason) => println!("stop {reason}"),
            Ok(seq) => {
                let (_, goal) = seq.assertion().ok_or("missing goal")?;
                println!("candidate {} {goal:?}", seq.items().len());
                for (use_site, entry, slot) in seq.assertion_citations() {
                    assert_eq!(entry.symbol(), &seq.items()[*slot].symbol);
                    let at = use_site.range();
                    assert_eq!(&text[at.start..at.end], use_site.spelling());
                    println!("slot {} {} {slot}", at.start, at.end);
                }
                let result = status::check_assertion_instance(
                    &graph, snapshot, &VerifierPolicy::release(), site);
                println!("release {result:?}");
            }
        }
    }
    Ok(())
}
""")
    subprocess.run(["cargo", "metadata", "--offline", "--format-version=1"],
                   cwd=probe, check=True, stdout=subprocess.DEVNULL)


def corpus(work):
    # Reuse the #125 byte manifest and #127 inventory, never their verdicts.
    pilot = runpy.run_path(str(P / "comparison/pilot-115.py"))
    source = (pilot["package"](work) / "src" / P / "terms.miz").read_bytes()
    inventory = pilot["inventory"](source)
    with open("docs/pilot-115-stops.tsv") as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    for row, item in zip(rows, inventory, strict=True):
        assert (row["start"], row["end"]) == (item["start"], item["end"])
    rows = [r for r in rows if r["outcome_or_stop"] == "shape"]
    groups = [[r for r in rows if {"1": 0, "0": 2}.get(r["by_count"], 1) == i]
              for i in range(3)]
    assert list(map(len, groups)) == [9, 19, 4]
    return groups[0] + groups[1] + groups[2], source


def build(work, name):
    probe = work / "probe"
    if name == "trial":
        subprocess.run(["patch", "-p1", "--fuzz=0", "--batch", "-i", HERE / "compound.patch"],
                       cwd=work / "processor", check=True)
    assert hashlib.sha256((probe / "Cargo.lock").read_bytes()).hexdigest() == (
        "26a51169f2e8fd4580de19c9311386b12c358bc549afaa32c450b76c1e8ab5c9")
    subprocess.run(["cargo", "build", "--locked", "--offline"], cwd=probe, check=True)
    return shutil.copy(work / "target/debug/application", work / name)


def replay(work, rows, name):
    binary = build(work, name)
    log = work / (name + ".log")
    with log.open("wb") as f:
        subprocess.run([binary, "tests.parsing.subsettrans.terms", *(r["start"] for r in rows)],
                       cwd=work / "integrated", stdout=f, check=True)
    return log.read_text().split("site ")[1:]


def controls(work):
    # Algorithm checkpoints, distinct from R4's local theorem blocks.
    unit = shutil.copytree(work / "unit", work / "controls")
    prefix = "import .laws; definition let a be set; algorithm point(a) -> set do "
    goal = "a = a or (a <> a & a <> a)"
    law = f"""definition let a,b be set; pred SameDef: same(a,b) means a = b; end;
theorem Truth: for a being set holds {goal} by SameDef;
theorem ExtraLaw: for a being set holds (same a,a) by SameDef;"""

    def check(claim, expected, slots=(), producer=law):
        (unit / "src/laws.miz").write_text(producer)
        (unit / "src/client.miz").write_text(prefix + f"assert {claim}; return a; end; end;")
        trace = subprocess.check_output([work / "trial", "client", str(len(prefix))],
                                        cwd=unit, text=True)
        assert trace.splitlines()[-1] == expected, trace
        assert tuple(map(int, re.findall(r"^slot \d+ \d+ (\d+)$", trace, re.M))) == slots, trace
        assert ("prerequisites ok" in trace) == (bool(slots) and producer == law), trace
        assert ("multi gate" in trace) == (len(slots) > 1), trace

    check(goal + " by Truth", "release Ok(())", (1,))
    check("(a = a or a <> a) & a <> a by Truth", UNPROVED, (1,))
    check(goal + " by Truth", UNPROVED, (1,), law.replace("holds a = a or", "holds a <> a or"))
    for refs, slots in [("Truth, Truth", (1, 1)), ("Truth, ExtraLaw", (1, 2)),
                        ("ExtraLaw, Truth", (2, 1))]:
        check(goal + " by " + refs, UNPROVED, slots)
    for refs in ["Truth, SameDef", "SameDef, Truth"]:
        check(goal + " by " + refs, "stop checker.definition.citation")
    check(goal, "stop s4.no-producer")


def focused(work, binary):
    unit = work / "unit"
    prefix = "import .laws; definition let a,b,c be set; algorithm point(a,b,c) -> set do "
    universal = "for z being set holds z = z"
    compound = "((for x being set holds x = x) & (for y being set holds y = y))"
    names = [f"C{i}" for i in range(33)]
    (unit / "src/laws.miz").write_text(
        "definition let a,b be set; pred SameDef: same(a,b) means a = b; end;\n"
        f"theorem Truth: {universal} by SameDef;\n"
        + "".join(f"theorem {name}: {compound} by SameDef;\n" for name in names))
    slots = {name: i for i, name in enumerate(["Truth", *names], 1)}
    ok, limit = "release Ok(())", "stop s4.compound-limit"

    def check(case, goal, refs, expected, seen=None):
        source = prefix + f"assert {goal} by {', '.join(refs)}; return a; end; end;"
        (unit / "src/client.miz").write_text(source)
        trace = subprocess.check_output([binary, "client", str(len(prefix))], cwd=unit, text=True)
        (work / f"{case}.log").write_text(trace)
        lines = trace.splitlines()
        assert lines[-1] == expected, (case, trace)
        print(case, expected)
        cites = re.findall(r"^cite \d+\.\.\d+ (\w+) Theorem$", trace, re.M)
        if expected == limit:
            assert cites == (refs if seen is None else seen), trace
            assert not any(s.startswith(("read ", "candidate ", "slot ", "prerequisites ",
                                         "multi gate", "release ")) for s in lines), trace
            return
        assert cites == refs * 2 and lines.count("prerequisites ok") == 1, trace
        assert ("multi gate" in lines) == (goal != universal and len(refs) > 1), trace
        actual = re.findall(r"^slot (\d+) (\d+) (\d+)$", trace, re.M)
        assert [(source[int(a):int(b)], int(i)) for a, b, i in actual] == [
            (name, slots[name]) for name in refs], trace
        candidate, = re.findall(r"^candidate \d+ (.+)$", trace, re.M)
        assert re.findall(r"^read (.+)$", trace, re.M) == [candidate, candidate], trace
        return candidate

    # Only the outer And counts. The quantified Truth and universal goal cost zero.
    check("total-0", universal, ["Truth"], ok)
    check("total-1", compound, ["Truth"], UNPROVED)
    for total in (31, 32, 33):
        check(f"total-{total}", compound, names[:total-1], limit if total == 33 else UNPROVED)
    for total in (32, 33):
        refs = names[:total]
        expected = ok if total == 32 else limit
        check(f"distributed-{total}", universal, refs, expected)
        check(f"interspersed-{total}", universal, [r for n in refs for r in ("Truth", n)], expected)
        check(f"duplicates-{total}", universal, ["C0"] * total, expected)
        check(f"reverse-{total}", compound, names[:total-1][::-1], UNPROVED if total == 32 else limit)
    check("stop-at-33", universal, names + ["Truth"], limit, seen=names)
    nested = "a = a"
    for _ in range(6):
        nested = f"({nested} & {nested})"
    assert check("nested-32", nested, names[:31], UNPROVED).count("And(") == 63

    # P = (a = b) and Q = (b = c) permit all four truth rows. The shared b
    # distinguishes P implies Q from its converse. Negation covers the whole And.
    for op, goal in [("And", "a = b & b = c"), ("Or", "a = b or b = c"),
                     ("Implies", "a = b implies b = c"), ("Iff", "a = b iff b = c"),
                     ("Not", "not (a = b & b = c)")]:
        tree = check(op, goal, ["Truth"], UNPROVED)
        a, b, _, c = re.findall(r"Var\(\d+\)", tree)
        assert len({a, b, c}) == 3
        operands = f"Eq({a}, {b}), Eq({b}, {c})"
        assert tree == (f"Not(And({operands}))" if op == "Not" else f"{op}({operands})"), tree
        check(f"{op}-33", goal, names[:32], limit)


def observations(rows, source, base, trial):
    yield ("line\tstart\tend\tformula\troot\tby\t#194\tcollection\titems\tslots\tprerequisites"
           "\tselected\tfirst_stop\ttrial_sha256")
    for row, before, after in zip(rows, base, trial, strict=True):
        start, end = row["start"], row["end"]
        assert before == f"{start} {end}\nstop {STOP}\n", before
        lines = after.splitlines()
        assert lines[0] == f"{start} {end}", after
        span, root, count = row["observed_span"], row["root"], int(row["by_count"])
        assert lines[1].startswith(f"shape {span} {root}("), after
        a, b = map(int, span.split(".."))
        assert source[int(start):a] == b"assert " and source[int(end)-1:int(end)] == b";"
        refs = list(re.finditer(rb"[^,\s]+", source[b:int(end)-1]))
        assert (not refs or refs[0][0] == b"by") and len(refs[1:]) == count
        collected, items, slots, prereqs, selected = "no", "-", "-", "-", "-"
        if lines[-1].startswith("stop "):
            reason = lines[-1][5:]
            assert not any(s.startswith(("candidate ", "prerequisites ", "slot ")) for s in lines)
            if reason == "s4.no-producer":
                assert count == 0
                first = reason
            else:
                marker = {"checker.operand-type": "operand ", "checker.definition.citation": "cite "}
                assert lines[-2].startswith(marker[reason]), after
                first = reason + " " + lines[-2].split(" ", 1)[1]
        else:
            candidate, = [s for s in lines if s.startswith("candidate ")]
            reads = [s[5:] for s in lines if s.startswith("read ")]
            assert len(reads) == 2 and reads[0] == reads[1] and reads[0].startswith(root + "(")
            # Keep the whole translation, optionally under the one Structure guard here.
            _, items, goal = candidate.split(" ", 2)
            guard = re.match(r"Implies\(App\(\d+, \[Var\(\d+\)\]\), ", goal)
            if guard:
                assert goal.endswith(")")
                goal = goal[guard.end():-1]
            assert goal == reads[0]
            ops = r"\b(Eq|Member|And|Or|Not|Iff|Implies|All|Exists)\("
            assert re.findall(ops, lines[1]) == re.findall(ops, goal)
            slots = re.findall(r"^slot (\d+) (\d+) (\d+)$", after, re.M)
            assert len(slots) == count > 0
            assert [(int(x), int(y)) for x, y, _ in slots] == [
                (b + m.start(), b + m.end()) for m in refs[1:]
            ]
            slots = ",".join(i for _, _, i in slots)
            assert lines[-1] == UNPROVED and lines.count("prerequisites ok") == 1, after
            collected, prereqs, selected = "yes", "ok", "unproved"
            first = "kernel.theorem.unproved" + (" (multi gate)" if "multi gate" in lines else "")
        digest = hashlib.sha256(("site " + after).encode()).hexdigest()
        yield "\t".join([row["line"], start, end, span, root, str(count), "shape", collected,
                         items, slots, prereqs, selected, first, digest])


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) < 3 or sys.argv[3:] not in ([], ["--focused"]):
        sys.exit("Run python3 tests/subsettrans/compound.py FORMAL_REPO NEW_DIRECTORY [--focused] without -O")
    formal, work = (Path(path).resolve() for path in sys.argv[1:3])
    os.environ.update(CARGO_BUILD_JOBS="4", CARGO_INCREMENTAL="0", CARGO_PROFILE_DEV_DEBUG="0",
                      CARGO_TARGET_DIR=str(work / "target"))
    prepare(work, formal)
    if sys.argv[3:]:
        focused(work, build(work, "trial"))
        sys.exit(0)
    rows, source = corpus(work)
    base = replay(work, rows, "base")
    trial = replay(work, rows, "trial")
    actual = work / "observed.tsv"
    actual.write_text("\n".join(observations(rows, source, base, trial)) + "\n")
    assert actual.read_bytes() == (HERE / "compound.tsv").read_bytes(), actual
    controls(work)
    print("S4: all 32 paired sites and 9 separate Algorithm controls matched")
