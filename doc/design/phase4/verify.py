"""Check the planning files only. --write regenerates dag.tsv from todo.md."""
import argparse
import csv
import hashlib
import re
import subprocess
from collections import Counter
from graphlib import CycleError, TopologicalSorter
from pathlib import Path

HERE = Path(__file__).resolve().parent
DESIGN = HERE.parent
BASE = "092f6fc3c688420c1fa8e80d789cb806d91ab37f"
HEADER = "id lane lead authority output freeze_requires implement_requires verify_requires".split()


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def unique(items, label):
    duplicates = [key for key, n in Counter(items).items() if n > 1]
    require(not duplicates, f"duplicate {label}: {duplicates}")


def table(path):
    lines = path.read_text(encoding="utf-8").splitlines()
    rows = list(csv.reader((s for s in lines if not s.startswith("#")), delimiter="\t"))
    require(len(rows) > 1 and all(len(r) == len(rows[0]) and all(r) for r in rows), f"bad TSV: {path}")
    return rows[1:]


def tasks():
    plan = (DESIGN / "todo.md").read_text(encoding="utf-8")
    section = plan.split("\n### Ready order\n", 1)[1].strip().split("\n\n", 1)[0]
    lines = section.splitlines()
    require(all(line.startswith("|") and line.endswith("|") for line in lines), "bad task table")
    head, bar, *data = [[x.strip() for x in line[1:-1].split("|")]
                        for line in lines]
    require(head == ["ID", "Lane", "Lead", "Authority", "Exclusive output", "F", "I", "V",
                     "Positive path and terminal check", "Negative or hold"]
            and len(bar) == 10, "bad task header")
    decisions = (DESIGN / "spec_phase4_19a_decisions.md").read_text()
    codes = set(re.findall(r"Q[1-6]-[0-9]+", decisions)) | {"H5", "H6", "H7", "RC", "LS"}
    codes.update(str(n) for n in range(1, 25))
    for row in data:
        require(len(row) == 10 and all(row) and row[1] in "S M A X G R".split(), f"bad task: {row}")
        require(re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9.-]*", row[0]), f"bad id: {row[0]}")
        require(set(row[3].split()) <= codes, f"unknown authority: {row[0]}")
    return data


def closure(graph):
    result = {}
    try:
        for k in TopologicalSorter(graph).static_order():
            result[k] = set(graph[k]).union(*(result[p] for p in graph[k]))
    except CycleError as error:
        raise ValueError(f"cycle: {error.args[1]}") from error
    return result


def validate_graph(rows):
    unique((r[0] for r in rows), "task")
    unique((r[4] for r in rows), "output")
    for r in rows:
        require(not {"-", "TBD", "?"}.intersection(r[2:5] + r[8:]) and r[8] != r[9],
                f"missing owner, output or condition: {r[0]}")
    pos = {r[0]: n for n, r in enumerate(rows)}
    graphs = [{} for _ in "FIV"]
    for r in rows:
        for g, cell in zip(graphs, r[5:8]):
            deps = [] if cell == "-" else cell.split()
            unique(deps, f"edge into {r[0]}")
            require(set(deps) <= pos.keys(), f"missing endpoint: {r[0]} {set(deps)-pos.keys()}")
            g[r[0]] = set(deps)
    f, i, v = graphs
    all_edges = {k: f[k] | i[k] | v[k] for k in pos}
    ordered = closure(all_edges)
    impl = closure(i)
    final = closure({k: i[k] | v[k] for k in pos})
    for t, parents in all_edges.items():
        for p in parents:
            require(pos[p] < pos[t], f"order: {p} must precede {t}")
        for p in i[t]:
            require(not any(p in impl[q] for q in i[t]), f"redundant I: {p} -> {t}")
        for p in v[t]:
            require(p not in i[t] and not any(p in final[q] for q in i[t] | v[t]),
                    f"redundant V: {p} -> {t}")
    # Independent safety and producer checks, never used for DAG generation.
    for t in ("S-LOCAL", "S-POL", "X-BASE"):
        require("S-PKG" in f[t], f"missing identity contract: {t}")
    require("TG-PIN" in f["S-LOCAL"], "missing TG interface contract")
    require("TG-PIN" in v["S-LOCAL"], "missing final TG authority")
    for r in rows:
        t, lane = r[:2]
        if lane in {"S", "A", "M"} and t != "PLAN":
            require("R0" in impl[t], f"recovery bypass: {t}")
            require(t in final["G1"], f"outside G1 verification: {t}")
            require(not impl[t] & {"G1", "G2", "G3"}, f"release barrier: {t}")
        if lane == "R":
            require("AUTH" in impl[t] and t in impl["R0"], f"repair not gated: {t}")
        require(t in final["G1"] | final["G2"] | final["G3"] | {"G1","G2","G3"},
                f"unconsumed task: {t}")
    for t, pin in {"M-SEQ": "X-BASE", "A-BOOL": "X-BASE", "M-DEF": "X-REL",
                   "A-NUM": "X-NUM", "A-DATA": "X-DATA"}.items():
        require(pin in f[t], f"missing Base freeze pin: {t}")
    require("M-EXPORT" in f["X-FORMAL"] and "M1c" not in f["X-FORMAL"], "missing export contract")
    require(not ordered["G1"] & {"M1c", "X-FORMAL"}, "Formal barrier")
    for t in ("M-SEQ", "A-BOOL"):
        require({"S-LOCAL", "X-BASE"} <= impl[t], f"missing local or Base source: {t}")
    for t, needs in {
        "AUTH": "PLAN", "X-BASE": "R0", "R-ENV": "AUTH",
        "R0": "R-ENV R-TRUST R-WORD R-DIAG R-ATP", "R-ATP": "R-ENV",
        "M1a": "M-SEQ S-CLAIM S-PKG", "M1b": "M1a S-IMPORT",
        "M-EXPORT": "M1a", "M1c": "M-EXPORT",
        "X-REL": "X-BASE", "X-NUM": "X-BASE", "X-DATA": "X-REL X-NUM",
        "M-DEF": "X-REL", "A-NUM": "X-NUM", "A-DATA": "X-DATA", "X-STD": "A-DATA",
        "SAT-CHECK": "SAT-EVAL", "S-CLAIM": "S-POL",
        "A1a": "A-BOOL S-PKG S-POL", "A1b": "A1a S-CLAIM",
        "M-ALIAS": "M-ACT S-IMPORT", "M-ROOT": "M-VIEW M-REG M-TPL",
        "A-CHECK": "A1b A-CALL", "A-EVID": "A-CHECK A-LOOP A-SCC A-GHOST",
        "M-IMPL": "M-ROOT A-CALL", "S-INDEX": "M-REG S-IMPORT", "A-NATIVE": "A-CALL A-MAP",
    }.items():
        require(set(needs.split()) <= impl[t], f"missing producer for {t}")
    for t in ("M1a", "A1a", "A1b"):
        require(not ordered[t] & {"X-REL", "X-NUM", "X-DATA", "X-STD"}, f"late Base barrier: {t}")
        require(not impl[t] & {"M-ALIAS", "M-TPL", "M-VIEW", "SAT-CHECK", "S-IMPORT",
                              "S-INDEX", "S-CACHE", "S-SCHED"}, f"early barrier: {t}")
    for t, deps in {"M1b": "SAT-CHECK", "M-EXPORT": "M1b", "S-TRACE": "M-EXPORT",
                    "A-LOOP": "A-DATA", "A-EVID": "M-MEAN A-NATIVE",
                    "X-STD": "M1b M-DEF", "X-FORMAL": "M1c A-PACK",
                    "G1": "S-SCALE S-TRACE", "G2": "X-MML", "G3": "X-FORMAL G2"}.items():
        require(set(deps.split()) <= final[t] - impl[t], f"verification boundary: {t}")
    return impl, final, [sum(map(len, g.values())) for g in graphs]


def validate_gaps(routes, final, refs):
    path = DESIGN / "spec_phase4_gap_index.tsv"
    source = table(path)
    unique((r[0] for r in source), "audit id")
    unique((r[0] for r in routes), "gap")
    audit = {r[0]: r[1:3] for r in source}
    require(len(audit) == 143 and {r[0]: r[1:3] for r in routes} == audit, "audit coverage/class/confidence mismatch")
    if refs:
        raw = refs / "mizar-phase4-20261211/gaps-all.tsv"
        expected = re.search(r"gaps-all.tsv SHA-256: (\w+)", path.read_text())[1]
        require(hashlib.sha256(raw.read_bytes()).hexdigest() == expected, "archive hash mismatch")
        original = table(raw)
        require(len(original) == len(audit) and {r[0]:r[1:3] for r in original} == audit,
                "archive mismatch")
        report = (refs / "mizar-phase4-19b-20261212/19b-1-report.md").read_text().splitlines()
    owners = {}
    for gap, kind, _, action, cause, key, t, checks, old, line, _ in routes:
        if refs:
            cells = [x.strip() for x in report[int(line)-1].strip("|").split("|")]
            require(cells[:3] == [gap, old, action], f"19B-1 mismatch: {gap}")
        require(action in "reuse revise merge retire new".split(), f"action: {gap}")
        require(cause in "asset backlog changed new safety performance quality process deferred".split(),
                f"cause: {gap}")
        require((t == "-") == (kind == "DEFER") == (cause == "deferred"), f"deferral: {gap}")
        require(owners.setdefault(key,t) == t, f"split responsibility: {key}")
        require(t in final if kind != "DEFER" else checks != "-", f"successor/guard: {gap}")
        if checks != "-":
            for q in checks.split(","):
                require(q in final and (t == "-" or t in final[q]), f"unlinked check: {gap} {q}")
    return len(owners)


def migration(rows, final, refs):
    # Compare historical provenance against the sealed input, never today's checkout.
    def git(*args):
        return subprocess.check_output(["git", *args], cwd=DESIGN.parents[1], text=True)

    paths = git("ls-tree", "-r", "--name-only", BASE, "doc/design").splitlines()
    ids = [{Path(p).stem for p in paths if p.startswith(f"doc/design/task_contracts/{lang}/")
            and p.endswith(".md")} for lang in ("en", "ja")]
    require(ids[0] == ids[1], "missing contract pair")
    top = git("show", BASE + ":doc/design/todo.md")
    def links(s):
        return set(re.findall(r"task_contracts/en/([^)/#]+)\.md", s))
    a = links(top)
    b = links(git("grep", "-h", "task_contracts/en/", BASE, "--", "doc/design/mizar-*/en/todo.md"))
    require({r[1] for r in rows if r[0]=="pair"} == ids[0] and a | b <= ids[0], "contract coverage")
    for src, old, origin, treatment, t in rows:
        require(t in final and treatment in "reuse revise merge retire".split(), f"route: {old}")
        if src == "pair":
            label = ("T" if old in a else "") + ("C" if old in b else "")
            require(origin == (label or "-"), f"link provenance: {old}")
        else:
            require(src == "todo" and re.search(r"\b"+re.escape(old)+r"\b",top), f"old label: {old}")
        if old.startswith(("MVM-", "EXEC-", "ALG-MVM-", "DOC16-")) or old in {
                "AST-COMPUTE", "AST-ARTIFACT", "AST-CORPUS", "COMPUTATION-REPLAY-SYNTAX"}:
            require(treatment == "retire", f"obsolete execution path: {old}")
    approved = refs / "mizar-phase4-19b2-19c-20261212/19b-2/plan/contract-index.tsv"
    require(rows == table(approved), "migration differs from approved redirects")
    return len(ids[0]), len(a), len(b), len(a | b)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--migration", type=Path, metavar="REFS",
                        help="also check original archives and predecessor links at the Phase 4 baseline")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    rows = tasks()
    routes = table(HERE/"successor-index.tsv")
    history = table(HERE/"contract-index.tsv")
    impl, final, edges = validate_graph(rows)
    keys = validate_gaps(routes, final, args.migration)
    unique((r[1] for r in history), "predecessor")
    require(not {r[1] for r in history}.intersection(final), "legacy dispatch")
    require(all(r[4] in final for r in history), "missing review owner")
    if args.migration:
        pairs, top, crate, union = migration(history, final, args.migration)
        print("PASS migration: archive SHA256 + audit + 19B-1 + approved redirects at", BASE)
        print(f"PASS contract pairs={pairs} top={top} crate={crate} union={union} todo labels={len(history)-pairs}")
    print(f"PASS gaps={len(routes)} unique subjects={keys} unmapped=0 duplicate owners=0")
    for col in (1, 3, 4):
        print(dict(sorted(Counter(r[col] for r in routes).items())))
    print("PASS tasks with lead, authority, unique output and both conditions",len(rows),dict(sorted(Counter(r[1] for r in rows).items())))
    print(f"PASS direct edges F/I/V={edges} cycles=0 missing endpoints=0 redundant I/V=0")
    print("PASS required producers, recovery hold, final verification, release boundaries")
    for t in ("M-SEQ","A-BOOL","M1a","A1a","A1b","M1b"):
        print(t, "I ancestors after R0:", " ".join(sorted(impl[t]-impl["R0"]-{"R0"})))
    # Projection has exactly one input. No index or prior DAG values enter the output.
    data = "".join("\t".join(row)+"\n" for row in [HEADER]+[r[:8] for r in rows]).encode()
    dag = HERE / "dag.tsv"
    if args.write:
        dag.write_bytes(data)
    require(dag.read_bytes() == data, "stale DAG: regenerate with --write")
    print("PASS todo.md -> dag.tsv byte match", hashlib.sha256(data).hexdigest())
    if args.self_test:
        def reject(label, fn, *inputs):
            try:
                fn(*inputs)
            except ValueError as err:
                require(label in str(err), f"unexpected failure: {err}")
                print("PASS rejected", label)
                return
            raise ValueError(f"accepted mutation: {label}")
        # A new delivery step may be inserted without changing historical counts.
        edit = [r.copy() for r in rows]
        at = next(n for n, r in enumerate(edit) if r[0] == "S-TRACE")
        edit[at][6] = "S-EXAMPLE"
        edit.insert(at, ["S-EXAMPLE", "S", "test", "H6", "sample", "-", "R0", "-",
                         "Read a sample", "Reject missing sample"])
        validate_graph(edit)
        print("PASS accepted plan extension")
        for t, field, value, label in [
                ("PLAN", 5, "M1b", "cycle"), ("A1a", 6, "Z0", "missing endpoint"),
                ("R-ATP", 6, "AUTH", "missing producer for R-ATP"),
                ("R0", 6, "R-WORD R-DIAG R-TRUST", "repair not gated: R-ATP"),
                ("S-LOCAL", 5, "-", "missing identity contract"),
                ("S-LOCAL", 5, "S-PKG", "missing TG interface contract"),
                ("S-LOCAL", 7, "-", "missing final TG authority"),
                ("M-SEQ", 6, "S-LOCAL", "missing local or Base source"),
                ("A-BOOL", 6, "S-LOCAL", "missing local or Base source"),
                ("M-SEQ", 5, "-", "missing Base freeze pin: M-SEQ"),
                ("A-BOOL", 5, "-", "missing Base freeze pin: A-BOOL"),
                ("M-DEF", 5, "-", "missing Base freeze pin: M-DEF"),
                ("A-NUM", 5, "-", "missing Base freeze pin: A-NUM"),
                ("A-DATA", 5, "-", "missing Base freeze pin: A-DATA"),
                ("X-FORMAL", 5, "M1c", "missing export contract"),
                ("M1c", 6, "M1b", "missing producer for M1c"),
                ("M-EXPORT", 7, "M1c", "cycle"),
                ("S-TRACE", 7, "M1c M-ALIAS S-SCHED S-UX", "Formal barrier"),
                ("M-DEF", 6, "M-ACT M1a", "missing producer for M-DEF"),
                ("A-NUM", 6, "A-MAP", "missing producer for A-NUM"),
                ("A-DATA", 6, "A-NUM A-STATE", "unconsumed task: X-DATA"),
                ("A1a", 9, "-", "missing owner"),
                ("M1b", 7, "-", "outside G1 verification"),
                ("A1a", 4, "boolean-e5", "duplicate output"),
                ("A1b", 6, "S-CLAIM", "missing producer"),
                ("S-LOCAL", 6, "PLAN", "recovery bypass")]:
            edit = [r.copy() for r in rows]
            next(r for r in edit if r[0]==t)[field] = value
            reject(label, validate_graph, edit)
        reject("audit coverage", validate_gaps, routes[:-1], final, None)
        reject("duplicate gap", validate_gaps, routes+routes[:1], final, None)
        edit = [r.copy() for r in routes]
        next(r for r in edit if r[0]=="B18B-TYPE-001")[6] = "M-DEF"
        reject("split responsibility", validate_gaps, edit, final, None)
        if args.migration:
            reject("contract coverage", migration, history[1:], final, args.migration)


if __name__ == "__main__":
    main()
