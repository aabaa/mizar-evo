# Read one saved report offline with jq -rs -f examples/analysis.jq report.json
# At a locked package root, resolve the chosen ref once. Keep each command's
# exit status alongside stdout, including reports from failed checks.
#   commit=$(git rev-parse --verify 'HEAD^{commit}')
#   cargo mizar semver-check --baseline "$commit" --check --json > api.json
#   cargo mizar deps --file src/port.miz --json > graph.json
#   cargo mizar deps-check --file src/port.miz --json > policy.json
# Without --check, even an insufficient bump can return success. Only
# deps-check evaluates policy. jq's exit status covers just the rendering.
# Top-level completeness is separate from optional footprint availability.
#
# To explain witnesses, use the same selector on an unchanged checkout.
# Use trusted captures only (jq cannot authenticate them or detect duplicate
# object keys). With jq 1.8.1, pass the saved deps graph alongside the check:
#   jq -rs --slurpfile graph graph.json -f examples/analysis.jq policy.json
# Example with abbreviated IDs for a deny from delta.port to shoal.reef:
#   Saved witness: port --direct import--> east --re-export--> reef@1.3.0
#   Without port -> east: port --direct import--> east2 --direct import--> reef@1.3.0
# A direct import of reef@2.0.0 would reach a different target.
# Each other direct entry gets one shortest route, even if longer overall.
# Only a fresh deps-check can assess a real edit.

def text:
  if type == "string" and length > 0 then . else error("expected text") end;
def flag:
  if type == "boolean" then . else error("expected boolean") end;

# Compare the entire shared capture, including scope and selected rows.
def paired_graph($reports):
  . as $p | $reports[0] as $g
  | if ($reports | length) != 1 or $g.command != "deps" or $g.success != true
      or $g.violations != [] or $p.command != "deps-check" or $p.schema_version != 1
      or $p.complete != true or ($p | has("error")) or ($p.violations | type) != "array"
      or $p.success != ($p.violations == []) or ($p.policy_active | type) != "boolean"
      or ($p.policy_active == false and $p.success == false)
      or ($g | del(.command,.success,.violations)) != ($p | del(.command,.success,.violations))
      or ($g.graph_id | text | test("^[0-9a-f]{64}\\z") | not)
      or $g.reverse_scope != "distinct reaching modules in selected closure"
    then error("expected complete deps and deps-check for exactly the same graph and scope")
    elif $g.nodes.core.path != "core" or ($g.edges | keys) != (($g.nodes | keys) - ["core"])
      or any($g.edges | to_entries[];
        .key as $id | $g.nodes[$id] as $n
        | $id != "\($n.path | text)@\($n.version | text)#\($n.package | text)"
          or (.value | has("core") | not)
          or any(.value[]; . != ["import"] and . != ["import","re-export"]))
    then error("invalid module identity or edge kinds")
    elif ($g.modules | type) != "array" or $g.modules == []
      or ($g.scope != "all" and ($g.modules | length) != 1)
      or ($g.modules | map(.module) | unique | length) != ($g.modules | length)
      or any($g.modules[]; .direct != $g.edges[.module] or .direct == null)
    then error("invalid selected modules")
    else $g end;

# Visit dependencies first so one best suffix per node suffices even in diamonds.
def dependency_order($g):
  {done: ["core"], pending: ($g.edges | keys)}
  | until(.pending == [];
      .done as $done
      | [.pending[] | select(($g.edges[.] | keys - $done) == [])] as $ready
      | if $ready == [] then error("cycle or unknown dependency")
        else .done += $ready | .pending -= $ready end)
  | .done;

# First hops are distinct. Break distance ties by canonical path, then full ID.
def entries($g; $best; $node):
  [$g.edges[$node] | keys[] | $best[.] | arrays]
  | sort_by(length, (.[0] as $id | $g.nodes[$id].path), .[0]);

def route($g):
  . as $path | ($path[0] | tojson) +
  ([range(1; length) as $i | $path[$i] as $to
    | $g.edges[$path[$i-1]][$to] as $kinds
    | (if $to == "core" then "implicit core" else "direct import" end)
      + (if $kinds == ["import","re-export"] then " + re-export" else "" end)
    | " --\(.)--> \($to | tojson)"] | join(""));

def explain($g; $order):
  (.source | text) as $src | .target as $dst
  | if ([$g.modules[].module] | index($src)) == null or ((has("target") and has("witness")) | not)
    then error("missing witness fields or unselected source") else . end
  | "Rule \(.rule | text | tojson) from \($src | tojson)",
    if (.rule | startswith("limit ")) and $dst == null and .witness == null then
      "  Count only (no target or path)"
    elif (.rule | startswith("deny ") or startswith("allow union ")) and ($dst | type) == "string" then
      (reduce $order[] as $n ({};
        if $n == $dst then .[$n] = [$n]
        elif $n != "core" then
          entries($g; .; $n)[0] as $suffix
          | if $suffix then .[$n] = [$n] + $suffix else . end
        else . end)) as $best
      | entries($g; $best; $src) as $paths
      | if $paths == [] or .witness != ([$src] + $paths[0]) then error("inconsistent saved witness") end
      | "  Saved witness: \(.witness | route($g))",
        (if $dst == "core" then "  Other entries (core is implicit and cannot be removed)"
         else "  Hypothetical reachability without the first edge (no policy recheck)" end),
        (if ($paths | length) == 1 then "    No other direct entry reaches this target"
         else $paths[1:][] | "    Still reachable: \(([$src] + .) | route($g))" end)
    else error("inconsistent violation rule or target") end;

if length != 1 then error("expected one report") else .[0] end
| if ($ARGS.named | has("graph")) then
    paired_graph($ARGS.named.graph) as $g
    | dependency_order($g) as $order
    | ["Saved deps-check success=\(.success) policy_active=\(.policy_active)",
       "scope=\(.scope | text | tojson) graph_id=\(.graph_id)",
       (.violations[] | explain($g; $order))][]
  else
  [if .schema_version != 1 then error("expected schema_version 1")
  elif .complete != true then error(.error // "analysis incomplete or completeness missing")
  elif .command == "semver-check" and (.changes | type) == "array" then
    "Git baseline \(.baseline | text) @ \(.commit | text) -> working tree \(.candidate | text)",
    "required \(.required_bump | text), minimum \(.minimum_version | text), sufficient=\(.sufficient | flag)",
    (.changes[] | "  \(.code | text) \(.change | text) \(.element | text) (requires \(.bump | text))")
  elif (.command == "deps" or .command == "deps-check") and (.violations | type) == "array" then
    # graph_id identifies the analyzed snapshot and graph. It is neither
    # a Git commit nor evidence of a proof. Compare scope separately.
    "scope=\(.scope | text | tojson) graph_id=\(.graph_id | text)",
    "policy_active=\(.policy_active | flag), reverse_scope=\(.reverse_scope | text)",
    (.violations[] |
      "  \(.rule | text) from \(.source | text)",
      if has("target") and .target == null and has("witness") and .witness == null then empty
      elif (.witness | type) == "array" and (.witness | length) > 0 then
        "  target \(.target | text) via \(.witness | map(text) | join(" -> "))"
      else error("missing violation route") end)
  else error("unknown command or missing report rows") end] as $details
| "\(.command) complete=true success=\(.success | flag)", $details[]
end
