# Use one unedited analysis_before_after.py --by-element result.
# jq -s --argjson report 0 --argjson index 1 -f examples/semver_other_rows.jq grouped.json
#
# Select by zero-based report and original changes[] index, even for an
# unresolved export. Keep its full label and null identity. The other rows
# witness this report's existing requirement. This does not predict the
# effect of reverting the selection.

def position: type == "number" and . >= 0 and . == floor;

if length != 1 or (.[0].reports | type) != "array" or (.[0].groups | type) != "array"
then error("expected one saved --by-element result") else .[0] end
| if ($report | position) and ($index | position) and $report < (.reports | length)
  then . else error("expected a report number and change index in range") end
| .reports[$report] as $source
| if ($source.required_bump | IN("MAJOR", "MINOR")) then .
  else error("report has no MAJOR or MINOR requirement") end
# A group may also contain observations from a different candidate.
| [.groups[] | .identity as $identity | .rows[]
   | select(.report == $report and .row.code != "W0304")
   | . + {identity: $identity}]
| sort_by(.index)
| map(select(.index == $index)) as $selected
| if ($selected | length) != 1 then error("select exactly one element change")
  else {
    source: $source,
    selected: $selected[0],
    all_change_rows: .,
    other_max_rows: map(select(.index != $index and .row.bump == $source.required_bump))
  } end
