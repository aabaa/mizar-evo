# From editors/vscode, run jq -e --rawfile lf test/fixtures/multiline-lf.miz --rawfile crlf test/fixtures/multiline-crlf.miz -f test/multiline.jq syntaxes/mizar.tmLanguage.json
# Isolated Oniguruma matches only. TextMate rule-stack behavior remains UNKNOWN.
.repository.argument as $arg |
([$lf, "\n", "fail(", "\"", "double", ");:: outside"],
 [$crlf, "\r\n", "@[label(7, ", "'", "single", ", 42)] :: resumed"])
  as [$source, $eol, $prefix, $quote, $style, $suffix] |
($source | split($eol)) as $lines |
($lines[0] | ltrimstr($prefix)) as $opening |
[$arg.patterns[] | select(.name == "string.quoted.\($style).mizar")] as $rules |
$rules[0] as $rule |
if ($lines | length == 4 and last == "" and all(.[]; test("[\r\n]") | not))
   and ($lines[0] | startswith($prefix + $quote))
   and $arg.applyEndPatternLast and ($rules | length == 1)
   and ([$opening, $opening + $eol] | all(.[]; test("^" + $rule.begin)))
   and ($rule.patterns | length == 1 and .[0].match != null)
   and ($lines[1] | contains("::") and (test($rule.end) | not))
   and ($lines[2] | contains("::=") and endswith($quote + $suffix))
   and ([$lines[2] | match($rule.patterns[0].match + "|" + $rule.end; "g").string]
        == ["\\\\", "\\" + $quote, $quote])
   and ($suffix | test("^" + $arg.end))
then "PASS \($style) \($eol | tojson) opener, continuation, escapes, close and argument exit"
else error("multiline \($style) rule or fixture mismatch")
end
