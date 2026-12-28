"""Compare the saved #300 typed tree with #601's set antecedent only.

Run with the #300 export directory and #601 tuple package directory.
No unfolding, witness choice, theorem checking or admission (§§9.9, 14.4).
"""

import hashlib
import json
from pathlib import Path
import re
import sys


def pinned(path, digest):
    data = path.read_bytes()
    if hashlib.sha256(data).hexdigest() != digest:
        raise ValueError(f"unexpected input {path}")
    return data


def project(rows, sources, statement):
    # #300 paths identify children, never variable names. A binding includes
    # its original file, declaration bytes, written type site and domain.
    def conjuncts(path):
        if rows[path][1] == "And":
            return conjuncts(path + ".0") + conjuncts(path + ".1")
        return [path]

    outer = rows["0.0"][2].split(",")
    guard = rows["0.0.0"]
    intro = rows["1"]
    assert guard[2:4] == [intro[3], intro[0]]
    formals = intro[5].split(",")
    actuals = {}
    for i, slot in enumerate(json.loads(intro[6])):
        formal = formals[slot]
        assert guard[-1].split(",")[i] == f"{slot}@{formal}"
        _, kind, binding = rows[f"0.0.0.{i}"]
        assert kind == "bound" and binding == outer[slot]
        actuals[formal] = binding

    *prefix, group = conjuncts("1.0")
    scope = group + ".0"
    site, kind, bindings, condition = rows[scope]
    assert len(prefix) == 3 and rows[group][1] == "group"
    assert (kind, condition) == ("Existential", "false")
    witnesses = bindings.split(",")
    assert len(witnesses) == len(set(witnesses)) == 5
    assert all(w.endswith("@set") for w in witnesses)
    clauses = conjuncts(scope + ".1")
    candidate, support, before, contexts, types, direct, finite, union, extension = clauses
    assert rows[support][2:4] == [rows["2"][3], rows["2"][0]]

    # Keep candidate and types in the same scope, including M -> goals.
    retained = {}
    for call in (candidate, types):
        operands = []
        for i, _ in enumerate(rows[call][-1].split(",")):
            _, tag, binding = rows[f"{call}.{i}"]
            assert tag == "bound"
            operands.append(actuals.get(binding, binding))
        retained[rows[call][0]] = operands
    candidate_args, type_args = retained.values()
    assert candidate_args[9:] == [outer[9], outer[10], witnesses[0], outer[14]]
    assert type_args[8:] == witnesses[1:4]

    # Read #601's thirteen parameter positions and stop at the implication.
    header, separator, _ = statement.partition(b"being set st")
    names = re.compile(rb"\w+").finditer(header, header.index(b"  for ") + 6)
    tokens = re.compile(rb"\w+|\S")
    target = tokens.finditer(statement, len(header) + len(separator), statement.index(b"implies"))
    # Outer binder or (receiver binder, declared field ordinal), then the
    # *one* existential tuple. No Structure itself occupies a set position.
    values = [outer[i] for i in (7, 10, 12, 13)]
    assert all(v.endswith("@set") for v in values)
    values.extend([(outer[4], "4"), (outer[4], "7"), (outer[5], "0"), (outer[5], "1")])
    positions = dict(zip(values + witnesses, names, strict=True))
    trace = []

    def clause(path):
        file, start, end = rows[path][0].split(":")
        text = sources[file][int(start):int(end)]
        edits = []
        for node, (location, tag, *args) in rows.items():
            if not node.startswith(path + ".") or tag not in ("bound", "field"):
                continue
            parent = node.rsplit(".", 1)[0]
            if tag == "field":
                owner, ordinal, declaration, _, _, result = args
                _, base, receiver = rows[node + ".0"]
                assert base == "bound" and actuals[receiver].split("@")[-1] == owner
                assert result == "set"
                value = (actuals[receiver], ordinal)
                trace.append((location, declaration, value))
            elif rows[parent][1] == "field":
                continue  # Replace the entire selection once.
            else:
                (binding,) = args
                value = actuals.get(binding, binding)
                if value not in positions:
                    # A nested quantifier can only supply its own descendants.
                    while parent != path:
                        if (rows[parent][1] in ("Universal", "Existential")
                                and binding in rows[parent][2].split(",")):
                            break
                        parent = parent.rsplit(".", 1)[0]
                    else:
                        raise ValueError(f"out-of-scope binding at {location}")
                    continue
                trace.append((location, binding, value))
            _, a, b = location.split(":")
            edits.append((int(a) - int(start), int(b) - int(start), positions[value].group()))
        for a, b, name in sorted(edits, reverse=True):
            text = text[:a] + name + text[b:]
        return text

    # Consume each target token exactly once, recording both source ranges.
    links = {}
    for i, path in enumerate((support, before, contexts, direct, finite, union, extension)):
        if i:
            assert next(target).group() == (b"holds" if i == 1 else b"&")
        expected = tokens.findall(clause(path))
        matched = [next(target) for _ in expected]
        assert [m.group() for m in matched] == expected, rows[path][0]
        links[rows[path][0]] = (matched[0].start(), matched[-1].end())
    assert next(target, None) is None
    return {
        "unresolved_statement": rows["0"][0],
        "unresolved_goals": [rows[p][0] for p in conjuncts("0.0.1")],
        "guard_and_definitions": [guard[0], intro[0], rows["2"][0]],
        "guard_actuals": actuals,
        "retained_prefix": [rows[p][0] for p in prefix],
        "existential": site,
        "conjunction": rows[scope + ".1"][0],
        "retained_typed_calls": retained,
        "set_guard_and_antecedent": links,
        "parameters": [(m.group().decode(), m.span(), v) for v, m in positions.items()],
        "uses": trace,
    }


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("comparison requires assertions")
    export, package = map(Path, sys.argv[1:])
    inventory = pinned(
        export / "inventory.sha256",
        "25bc3b5fd79317ec5745961f55ebfe215adf38812fc11ce34d642b9261f75f9d",
    )
    sources = {p: pinned(export / p, h) for h, p in map(str.split, inventory.decode().splitlines())}
    data = pinned(
        export / "comparison.out",
        "61e4ed9d996c2d626c9cee181d4b7d118e2d79c5319a96f969567beb072499a0",
    )
    rows = {key: row for key, *row in (line.split("\t") for line in data.decode().splitlines())}
    pinned(
        package / "src/fol/syntax.miz",
        "57b2958f4ad209bca807fe1a98508fca7adb136460ad7aa90fc767afe12a7ed9",
    )
    pinned(
        package / "src/source/proof_obligations.miz",
        "dc7ad25f128189228c6b953783f9cb699b5d778c9a7d0400d98fab8a6849bffb",
    )
    statement = pinned(
        package / "src/source/support_boundary.miz",
        "9639e6736e637050669ebd95a693633bbaad82b0e849a9a23721532eacb2535c",
    )

    # Synthetic mixed tuple: redirect only the nested direct-set stat use
    # to a same-spelling declaration in a different copy of the scope.
    use = "formal/source/conditional_obligations.miz:9433:9437"
    (node,) = (p for p, row in rows.items() if row[0] == use)
    foreign = [use, "bound", rows[node][2].replace("formal/", "other/")]
    try:
        project(rows | {node: foreign}, sources, statement)
    except ValueError as error:
        assert str(error) == f"out-of-scope binding at {use}"
        print("Synthetic mixed tuple rejected:", error, file=sys.stderr)
    else:
        raise AssertionError("accepted a foreign witness")
    print(json.dumps(project(rows, sources, statement), indent=2))
