# Where should I look after a public API change?

The [recital package](stdio-explorer/recital/Cargo.toml) imports two versions
of `chime`. Change the public statement of `Pulse` in the `brass` copy only.
Which consumer modules have a direct import or a route through a re-export?

## Capture both reports from one fixed checkout

Run the Bash blocks in order from the repository root on Linux with Git, jq
and this checkout's `cargo-mizar` on PATH. The consumer already has a lockfile.
Generate a separate lock for the excluded provider package. Keep the temporary
checkout private and unchanged while both commands read it.

```bash
set -euo pipefail
export CARGO_NET_OFFLINE=true
reader=$PWD/examples/analysis.jq
out=$(mktemp -d)
mkdir "$out/recital"
git archive HEAD:examples/stdio-explorer/recital | tar -x -C "$out/recital"
cd "$out/recital"
git init -q
git config user.name Example
git config user.email example@example.invalid
(cd brass && cargo generate-lockfile --offline)
cat > brass/src/tone.miz <<'EOF'
public lemma Pulse: for x being object holds x = x
proof let x be object; thus x = x; end;
EOF
git add -f .
git commit -qm baseline
base=$(git rev-parse HEAD)
sed -i 's/being object/being set/g' brass/src/tone.miz
git commit -qam candidate
candidate=$(git rev-parse HEAD)

api=0
(cd brass && cargo mizar semver-check --baseline "$base" --check --json) > ../api.json || api=$?
graph=0
cargo mizar deps --all --json > ../graph.json || graph=$?
test "$(git rev-parse HEAD)" = "$candidate"
test -z "$(git status --porcelain --ignored)"
cd "$out"
printf 'baseline=%s candidate=%s brass/semver-check=%s recital/deps-all=%s\n' \
  "$base" "$candidate" "$api" "$graph" | tee capture.txt
test "$api" = 1
test "$graph" = 0
sha256sum capture.txt api.json graph.json > SHA256SUMS
pwd
```

## Read the provider's reason

Stay in the printed directory. Keep the capture record and checksums with
the reports. Checksums detect file swaps within a trusted capture. If the
origin is unknown or the checks fail, capture again.

```bash
sha256sum -c SHA256SUMS
git -C recital diff "$base" "$candidate" -- brass/src/tone.miz
jq -rs -f "$reader" api.json
```

Check the baseline commit against `capture.txt`. Expect a complete report
with W0301 for both `chime.tone lemma Pulse` and its export via `chime.score`.
The domain changed from `object` to `set`. W0304 explains exit 1 under
`--check` because the candidate remains at 1.2.0 and the minimum is 2.0.0.

The report's `commit` identifies the **baseline**. Its `candidate` is a version
string. Neither identifies the working source in the consumer graph.
The displayed `element` also lacks the full declaration identity. Keep the
reports separate even when names and versions agree.

## Follow the consumer's edges

Open just the saved `deps --all` graph. Start at each selected consumer's
direct targets and use each full target ID to look up one more hop.

```bash
jq -es '
  if length != 1 then error("expected one graph") else .[0] end
  | if .schema_version != 1 or .command != "deps" or .scope != "all"
       or .complete != true or .success != true
    then error("expected complete deps --all") else . end
  | {scope, graph_id, imports: [
      .modules[] as $consumer
      | ($consumer.direct | keys[] | select(. != "core")) as $target
      | {consumer: $consumer.module, direct: $target,
         reexports: [.edges[$target] | to_entries[]
                     | select(.value | index("re-export")) | .key]}
    ]}' graph.json
```

Check the package paths against the saved checkout's `Cargo.toml`. For
`brass` at **1.2.0**, inspect these two module routes.

| Consumer | Direct import | Re-exported by that import |
| --- | --- | --- |
| `recital.encore` | `chime.tone` | — |
| `recital.duet` | `chime.score` | `chime.tone` |

Keep the other `duet` route through `wood` at **2.1.0** separate. Even the
two `score` source hashes match. Stay within this graph and scope. These
routes identify modules to investigate. They establish neither use of
`Pulse` nor any breakage or compatibility verdict.

## Which dependencies do three entries share?

Start from the repository root in a fresh shell with Bash and Python 3.9+.
Add a third entry to a temporary copy. It imports the same tone directly
and through a re-export, plus a module with an unavailable public inventory.

```bash
set -euo pipefail
export CARGO_NET_OFFLINE=true
out=$(mktemp -d)
cp -R examples/stdio-explorer/recital "$out/"
mkdir "$out/recital/src/stage"
echo 'reserve z for set;' > "$out/recital/src/unknown.miz"
echo 'import alto.score as Horn, alto.tone as Solo, recital.unknown;' > "$out/recital/src/stage/coda.miz"
(cd "$out/recital" && cargo mizar deps --all --json) > "$out/graph.json"
mapfile -t ids < <(jq -r '.modules[].module as $id
  | select(.nodes[$id].path != "recital.unknown") | $id' "$out/graph.json")
python3 examples/analysis_consumers.py --entries "$out/graph.json" "${ids[@]}"
```

Check the full IDs in the [offline reader](analysis_consumers.py) output.
All three reach `chime.tone` 1.2.0. Only `duet` and `stage.coda` reach
`chime.score` 1.2.0. Both 2.1.0 modules are unique to `duet`, and
`recital.unknown` is unique to `stage.coda`. Core edges appear separately.

The producer reports two visible theorems for `duet` and one for `encore`.
Their interface bytes overlap. Keep each row separate. For `stage.coda`
both metrics are null, while `recital.unknown` itself imports only core
and has zero visible theorems.
