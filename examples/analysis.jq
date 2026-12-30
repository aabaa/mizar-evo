# Read one saved report offline with jq -rs -f examples/analysis.jq report.json
# At a locked package root, resolve the chosen ref once. Keep each command's
# exit status alongside stdout, including reports from failed checks.
#   commit=$(git rev-parse --verify 'HEAD^{commit}')
#   cargo mizar semver-check --baseline "$commit" --check --json > api.json
#   cargo mizar deps --file src/quay.miz --json > graph.json
#   cargo mizar deps-check --all --json > policy.json
# Without --check, even an insufficient bump can return success. Only
# deps-check evaluates policy. jq's exit status covers just the rendering.
# Top-level completeness is separate from optional footprint availability.

def text:
  if type == "string" and length > 0 then . else error("expected text") end;
def flag:
  if type == "boolean" then . else error("expected boolean") end;

if length != 1 then error("expected one report") else .[0] end
| [if .schema_version != 1 then error("expected schema_version 1")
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
