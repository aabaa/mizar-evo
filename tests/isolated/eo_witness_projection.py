"""Compare original typed trees without admitting its definitions.

Run with the #300 export directory and #601 tuple package directory.
Or use --branch EXPORT FORMAL_REPO for the fixed #362 guarded comparison.
--ledger EXPORT FORMAL_REPO uses the two-root ledger.tsv in the same format
with prefix not (child 0) and equality (children 0,1) carrying operator sites.
The emitted conditional is a separate checker input, never proof of the open
statement or authority to use either definition (§§9.9, 14.4, 15.3).
"""

import hashlib
import json
from pathlib import Path
import re
import subprocess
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

    if statement is None:
        # A second simultaneous substitution, scoped to this support call.
        definition = rows["2"]
        params = definition[5].split(",")
        assert json.loads(definition[6]) == [0, 1, 2]
        assert rows[support][-1].split(",") == [f"{i}@{b}" for i, b in enumerate(params)]
        arguments = [outer[7], outer[12], witnesses[4]]
        for i, expected in enumerate(arguments):
            _, tag, binding = rows[f"{support}.{i}"]
            assert tag == "bound" and actuals.get(binding, binding) == expected
        substitutions = dict(zip(params, arguments, strict=True))

        def spelling(site):
            file, a, b = site.split("@")[0].split(":")
            return sources[file][int(a):int(b)]

        # Keep both local L's in support distinct from the declaration site.
        # Check the source binding before applying either simultaneous map.
        uses = {}
        for node, (location, tag, *args) in rows.items():
            if tag != "bound":
                continue
            (binding,) = args
            assert spelling(binding) == spelling(location)
            parent = node.rsplit(".", 1)[0]
            while "." in parent:
                if (rows[parent][1] in ("Universal", "Existential")
                        and binding in rows[parent][2].split(",")):
                    break
                parent = parent.rsplit(".", 1)[0]
            else:
                mapping = {"0": {}, "1": actuals, "2": substitutions}[parent]
                if binding not in mapping:
                    raise ValueError(f"out-of-scope binding at {location}")
                binding = mapping[binding]
            assert binding.split("@")[-1] == args[0].split("@")[-1]
            uses[node] = binding

        def instance(path, stop=None):
            file, start, end = rows[path][0].split(":")
            start = int(start)
            end = int(rows[stop][0].split(":")[1] if stop else end)
            text = sources[file][start:end]
            edits = []
            for node, binding in uses.items():
                if node.startswith(path + "."):
                    _, a, b = rows[node][0].split(":")
                    if int(b) <= end:
                        edits.append((int(a) - start, int(b) - start, spelling(binding)))
            for a, b, name in sorted(edits, reverse=True):
                text = text[:a] + name + text[b:]
            return text.decode()

        # Keep the entire outer binder list, the declaration context and
        # seven whole clauses under one existential. Cite finiteness without
        # unfolding fol_set_members or converting any object to a set.
        selected = [support, before, contexts, direct, finite, union, extension]
        header = instance(scope, scope + ".1")
        projected = header + " &\n      ".join(map(instance, selected))
        _, _, row, _ = conjuncts("2.0")
        _, bound = conjuncts("0.0.1")
        conditional = f"""theorem JointIntroductionRows:
  {instance("0.0", "0.0.0")}{instance(prefix[1])} &
    ({projected})
  holds fol_set_members(static_keys) & fol_set_members(K) &
    {instance(contexts)} &
    {instance(row)} &
    {instance(bound)}
  by TrSupportDef, FolFiniteDef;
"""
        # Whole original declarations for the separate bounded check.
        prelude = ""
        for module, spans in {
            "fol/syntax": [(8, 10), (24, 27), (172, 204), (213, 244), (252, 259)],
            "source/types": [(36, 44)],
            "source/definitions": [(11, 22)],
            "source/proof_obligations": [(13, 17), (65, 74)],
            "source/staged_origins": [(10, 18), (40, 52)],
        }.items():
            lines = sources[f"formal/{module}.miz"].decode().splitlines(True)
            for first, last in spans:
                prelude += "".join(lines[first - 1:last])
        return {
            "original": instance("0"),
            "outer": outer,
            "guard_actuals": actuals,
            "hypothetical_body": instance("1.0"),
            "prefix": prefix,
            "tuple": {
                "scope": scope, "bindings": witnesses, "clauses": clauses,
                "support": {
                    "call": support, "actuals": substitutions,
                    "hypothetical_body": instance("2.0"),
                    "row_scopes": {p: r[2].split(",") for p, r in rows.items()
                                   if p.startswith("2.") and r[1] == "Existential"},
                },
            },
            "effective_bindings": uses,
            "residual": {
                "definition_forward": [(guard[0], intro[0]), (rows[support][0], definition[0])],
                "stamp_and_stage": [prefix[0], prefix[2]],
                "typed_calls": retained,
                "goals": list(map(instance, conjuncts("0.0.1"))),
                "TrLedgerDef": "no checked root in this export",
            },
            "projected_clauses": selected,
            "checker_input": prelude + conditional,
        }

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


def ledger(rows, sources):
    # Two fresh comparison roots, TrLedgerNoSelfDependency and TrLedgerDef.
    # Resolve each occurrence in its own source scope before specialization.
    def spelling(site):
        file, a, b = site.split("@")[0].split(":")
        return sources[file][int(a):int(b)].decode()

    outer = rows["0.0"][2].split(",")
    call, definition = rows["0.0.0.0"], rows["1"]
    parameters = definition[5].split(",")
    assert call[2:4] == [definition[3], definition[0]]
    assert json.loads(definition[6]) == list(range(4))
    assert call[-1].split(",") == [f"{i}@{b}" for i, b in enumerate(parameters)]
    assert [rows[f"0.0.0.0.{i}"][2] for i in range(4)] == outer[:4]
    actuals = dict(zip(parameters, outer[:4], strict=True))
    scopes = {p: r[2].split(",") for p, r in rows.items()
              if r[1] in ("Universal", "Existential")}
    scopes["1"] = parameters
    uses = {}
    for path, (site, kind, *args) in rows.items():
        if kind != "bound":
            continue
        (binding,) = args
        parent = path
        while "." in parent:
            parent = parent.rsplit(".", 1)[0]
            if binding in scopes.get(parent, ()):
                break
        else:
            raise ValueError(f"out-of-scope binding at {site}")
        uses[path] = actuals.get(binding, binding)
        assert spelling(site) == spelling(binding) == spelling(uses[path])
        assert uses[path].split("@")[-1] == binding.split("@")[-1]

    guard, row = "1.0.0.1", "1.0.1"
    (key,), (index, value), witnesses, (dependency,), nested = [
        bs for p, bs in scopes.items() if p.startswith("1.")
    ]
    locals_ = [key, index, value, dependency, *witnesses, *nested]
    assert len(witnesses) == 6 and len(set(locals_)) == 15
    assert all(b.endswith("@set") for b in locals_ + outer[1:])
    assert rows[guard + ".0.1"][1] == "not"
    assert uses[guard + ".0.1.0.0"] == key
    assert rows[row + ".0.0"][2:4] == rows["0.0.0.1"][2:4]
    assert [uses[f"{row}.0.0.{i}"] for i in range(3)] == [outer[2], index, value]
    assert spelling(index) == spelling(outer[4])
    (eq,) = (p for p, r in rows.items() if r[1] == "=")
    assert uses[eq + ".0"] == value
    original = "0.0.0.1.2"
    constructor = rows[original]
    assert constructor[2].endswith(":tr_row")
    calls = [p for p, r in rows.items() if r[1] == "apply" and r[2] == constructor[2]]
    for path, args in zip(calls, [outer[5:], witnesses[:5], nested], strict=True):
        assert rows[path][3] == constructor[3] and rows[path][5:] == constructor[5:]
        assert [uses[f"{path}.{i}"] for i in range(5)] == args
    assert calls[1] == eq + ".1"

    # Rename only the theorem's five row arguments to avoid capturing them
    # under the ledger's identically spelled existential. Preserve every
    # conjunct, including the inner row's dependency on this particular K.
    def instance(path, replacements):
        file, start, end = rows[path][0].split(":")
        start = int(start)
        text = sources[file][start:int(end)]
        edits = []
        for node, binding in uses.items():
            if node.startswith(path + ".") and binding in replacements:
                owner, a, b = rows[node][0].split(":")
                assert owner == file and start <= int(a) < int(b) <= int(end)
                edits.append((int(a) - start, int(b) - start, replacements[binding]))
        for a, b, name in sorted(edits, reverse=True):
            text = text[:a] + name.encode() + text[b:]
        return text.decode()

    fresh = {b: spelling(b) + "0" for b in outer[5:]}
    assert set(fresh.values()).isdisjoint(map(spelling, locals_ + outer))
    instance_row = instance(original, fresh)
    body = instance(row + ".0.1", {value: instance_row})
    conditional = f"""theorem LedgerGuardedRow:
  for S being FolSignature holds
  for U, O, failed, i, {", ".join(fresh.values())} being set st
    {instance(guard, {})} &
    {instance(row, {})}
  holds {instance(guard, {})} &
    ({instance("0.0.0.1", fresh)} implies
      {body});
"""
    prelude = ""
    for module, spans in {
        "fol/syntax": [(8, 14), (24, 351), (362, 367)],
        "fol/binding": [(8, 14), (66, 139), (252, 274)],
        "source/translation": [(119, 155)],
        "source/proof_obligations": [(13, 17), (50, 62)],
    }.items():
        lines = sources[f"formal/{module}.miz"].decode().splitlines(True)
        for first, last in spans:
            prelude += "".join(lines[first - 1:last])
    return {
        "original": instance("0", {}), "ledger_body": instance("1.0", {}),
        "roots": rows, "actuals": actuals, "effective_bindings": uses,
        "guard": guard, "row": row, "equality": eq, "row_calls": calls,
        "renamed_outer": fresh, "row_instance": {index: outer[4], value: instance_row},
        "unresolved": {
            "ledger_forward": [call[0], definition[0]],
            "reason": "Structure guard, ledger call and five clauses exceed six atoms",
            "row_components": "row equality supplies no component identification",
            "goal": instance("0.0.1", {}),
        },
        "checker_input": prelude + conditional,
    }


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("comparison requires assertions")
    branch = sys.argv[1:2] in (["--branch"], ["--ledger"])
    export, package = map(Path, sys.argv[2:] if branch else sys.argv[1:])
    inventory = pinned(
        export / "inventory.sha256",
        "25bc3b5fd79317ec5745961f55ebfe215adf38812fc11ce34d642b9261f75f9d",
    )
    is_ledger = sys.argv[1:2] == ["--ledger"]
    data = pinned(
        export / "ledger.tsv",
        "5503ca081f63d6ec41d86c5f625acd0be063a1f34ee61b699e29596014516922",
    ) if is_ledger else pinned(
        export / "comparison.out",
        "61e4ed9d996c2d626c9cee181d4b7d118e2d79c5319a96f969567beb072499a0",
    )
    rows = {key: row for key, *row in (line.split("\t") for line in data.decode().splitlines())}
    files = list(map(str.split, inventory.decode().splitlines()))
    if branch:
        revision = "673ea5d60fc8c5e04afbcdacbc7f9e67088fe797"
        sources = {}
        for h, p in files:
            source = subprocess.check_output(["git", "-C", package, "show", f"{revision}:{p}"])
            if hashlib.sha256(source).hexdigest() != h:
                raise ValueError(f"changed original {p}")
            sources[p] = source
        if is_ledger:
            print(json.dumps(ledger(rows, sources), indent=2))
            sys.exit()
        result = project(rows, sources, None)
        # The final k in L cannot use the direct row's identically named
        # dependency set. Both are set binders from the same definition.
        direct, indirect = result["tuple"]["support"]["row_scopes"].values()
        assert (len(direct), len(indirect)) == (5, 6)
        use = "formal/source/proof_obligations.miz:3050:3051"
        (node,) = (p for p, r in rows.items() if r == [use, "bound", indirect[4]])
        try:
            project(rows | {node: [use, "bound", direct[3]]}, sources, None)
        except ValueError as error:
            assert str(error) == f"out-of-scope binding at {use}"
            print("Sibling row rejected:", error, file=sys.stderr)
        else:
            raise AssertionError("mixed support rows")
        print(json.dumps(result, indent=2))
        sys.exit()
    sources = {p: pinned(export / p, h) for h, p in files}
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
