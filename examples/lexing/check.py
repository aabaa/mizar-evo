"""Exercise a built explain_lexing binary on fresh disk sources."""
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import unittest

BINARY = Path(sys.argv.pop(1)).resolve()
DEMO = (Path(__file__).parent / "src/demo.miz").read_bytes().replace(b"\r\n", b"\n")


class Lexing(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.path = Path(folder.name) / "project/src/demo.miz"
        self.path.parent.mkdir(parents=True)
        self.path.write_bytes(DEMO)

    def inspect(self, *args, ok=True):
        result = subprocess.run([BINARY, "sample", self.path, *args], text=True, capture_output=True, timeout=10)
        self.assertEqual(result.returncode, 0 if ok else 1, result)
        return result.stdout if ok else result.stderr

    def test_same_characters_change_split_and_grouping(self):
        output = self.inspect("?a++~b!++c")
        header, first, second = output.split("\nbytes ")
        self.assertNotRegex(header, r"(?m)^(parse|lex|preprocess) ")
        self.assertIn('symbol "++~" Functor sample.demo#local:3:++~ at 362..365 active-from=384', header)
        self.assertIn('operator "++" at 222..226 Infix(Left) precedence=80 boundary=238 listed=true', header)
        self.assertIn('parser input "++" Infix(Left) precedence=80 active-from=238', header)
        self.assertEqual(re.findall(r'^#\d+ .*? "(.*)"$', first, re.M), ["a", "++", "~", "b", "!", "++", "c"])
        self.assertEqual(re.findall(r'^#\d+ .*? "(.*)"$', second, re.M), ["a", "++~", "b", "!", "++", "c"])
        self.assertIn('PrefixExpression 308..311 "~b!"', first)
        self.assertIn('PostfixExpression 309..311 "b!"', first)
        self.assertIn('InfixExpression 305..311 "a++~b!"', first)
        self.assertIn('InfixExpression 406..411 "b!++c"', second)
        self.assertNotIn("PrefixExpression", second)
        early = self.inspect("?a++b")
        self.assertIn("available Infix(NonAssociative) precedence=64 at 94..96", early)
        self.assertNotIn("available Infix(Left)", early)
        self.assertIn("available Infix(Left) precedence=80 at 222..226", first)
        quoted = self.inspect("222..226")
        self.assertIn("StringRequired", quoted)
        self.assertIn("OperatorDeclaration", quoted)
        self.assertNotIn("InfixExpression", quoted)
        uses = self.inspect("=++")
        self.assertIn("visible=[] binding=false\n  FunctorPattern", uses)
        self.assertEqual(uses.count("    NonAssociative precedence=64"), 1)
        self.assertEqual(uses.count("    Left precedence=80"), 3)

    def test_operator_declaration_visibility(self):
        report = self.inspect("@222..226")
        self.assertIn('selected "++" at 222..226 Infix(Left) precedence=80 module=sample.demo boundary=238', report)
        _, visible = report.split("\nvisible tokens=3\n")
        visible, hidden = visible.split("\nnot-visible tokens=2\n")
        self.assertTrue(hidden.endswith("unknown tokens=0\n"))
        self.assertEqual(re.findall(r"^#.*", visible, re.M), [
            '#84 306..308 UserSymbol "++"', '#88 311..313 UserSymbol "++"', '#119 408..410 UserSymbol "++"',
        ])
        self.assertEqual(re.findall(r"^  InfixExpression (\S+) recovered=false$", visible, re.M),
                         ["305..311", "305..314", "406..411"])
        selected = "available Infix(Left) precedence=80 at 222..226"
        default = "available Infix(NonAssociative) precedence=64 at 94..96"
        for row in re.split(r"(?m)^#", visible)[1:]:
            self.assertIn(selected, row)
            self.assertIn(default, row)
        self.assertEqual(re.findall(r"^#\d+ (\S+)", hidden, re.M), ["94..96", "202..204"])
        self.assertNotIn(selected, hidden)
        self.assertIn(default, hidden)

    def test_operator_parent_selections(self):
        report = self.inspect("parents@222..226")
        header, selections = report.split("\nparents=3\n")
        self.assertTrue(header.endswith(
            'selected "++" at 222..226 Infix(Left) precedence=80 module=sample.demo boundary=238'))
        self.assertEqual(selections.splitlines(), [
            'parent 305..311 InfixExpression recovered=false loaded="a++~b!"',
            '  #84 306..308',
            'parent 305..314 InfixExpression recovered=false loaded="a++~b!++c"',
            '  #88 311..313',
            'parent 406..411 InfixExpression recovered=false loaded="b!++c"',
            '  #119 408..410',
        ])

    def test_outermost_operator_parents(self):
        report = self.inspect("outermost@222..226#119,84,88,84")
        header, selection = report.split(
            'selected "++" at 222..226 Infix(Left) precedence=80 module=sample.demo boundary=238\n')
        self.assertNotRegex(header, r"(?m)^(parse|lex|preprocess) ")
        self.assertEqual(selection.splitlines(), [
            'duplicate #84',
            'units=2',
            'unit p1 305..314 InfixExpression loaded="a++~b!++c"',
            '  #84 306..308 parent=p0 305..311 -> p1 305..314',
            '  #88 311..313 parent=p1 305..314 -> p1 305..314',
            'unit p2 406..411 InfixExpression loaded="b!++c"',
            '  #119 408..410 parent=p2 406..411 -> p2 406..411',
        ])

    def test_operator_slices(self):
        report = self.inspect("slices@222..226#119,84,88,84")
        header, selection = report.split(
            'selected "++" at 222..226 Infix(Left) precedence=80 module=sample.demo boundary=238\n')
        self.assertNotRegex(header, r"(?m)^(parse|lex|preprocess) ")
        self.assertEqual(selection.splitlines(), [
            'duplicate #84',
            'units=2',
            'unit p1 305..314 InfixExpression loaded="a++~b!++c"',
            '  #84 306..308 parent=p0 305..311 -> p1 305..314',
            '  #88 311..313 parent=p1 305..314 -> p1 305..314',
            '  inner p0 305..311 original="a++~b!"',
            '  outer-exclusive p1 311..314 original="++c"',
            'unit p2 406..411 InfixExpression loaded="b!++c"',
            '  #119 408..410 parent=p2 406..411 -> p2 406..411',
            '  separate p2 406..411 original="b!++c"',
        ])
        inner, exclusive, separate = re.findall(r'original="(.*)"', selection)
        self.assertEqual((inner + exclusive).encode(), DEMO[305:314])
        self.assertEqual(separate.encode(), DEMO[406:411])

    def test_operator_folds(self):
        report = self.inspect("fold@222..226#119,84,88,84/p1")
        self.assertEqual(self.path.read_bytes(), DEMO)
        header, views = report.split("\nfolded=")
        self.assertNotRegex(header, r"(?m)^(parse|lex|preprocess) ")
        self.assertIn("duplicate #84\nunits=2\nunit p1 305..314 ", header)
        self.assertIn("  #84 306..308 parent=p0 305..311 -> p1 305..314\n", header)
        self.assertIn("  #88 311..313 parent=p1 305..314 -> p1 305..314\n", header)
        self.assertIn("  #119 408..410 parent=p2 406..411 -> p2 406..411\n", header)
        folded, rest = views.split("\nreopened p1=")
        reopened, expanded = rest.split("\nexpanded=")
        tail = DEMO[314:406] + b"<p2>" + DEMO[411:]
        self.assertEqual(json.loads(folded).encode(), DEMO[:305] + b"<p1>" + tail)
        self.assertEqual(json.loads(reopened).encode(), DEMO[:305] + b"<p0>" + DEMO[311:314] + tail)
        self.assertEqual(json.loads(expanded).encode(), DEMO)

    def test_operator_fold_clicks(self):
        report = self.inspect("click@222..226#119,84,88,84/p1/"
                              "4,304,305,306,307,308,309,310,311,312,403,404,405,406,407,408,409")
        self.assertEqual(self.path.read_bytes(), DEMO)
        header, views = report.split("\nreopened p1=")
        self.assertNotRegex(header, r"(?m)^(parse|lex|preprocess) ")
        reopened, rest = views.split("\nexpanded=")
        expanded, *clicks = rest.splitlines()
        self.assertEqual(json.loads(reopened).encode(),
                         DEMO[:305] + b"<p0>" + DEMO[311:406] + b"<p2>" + DEMO[411:])
        self.assertEqual(json.loads(expanded).encode(), DEMO)
        self.assertEqual(clicks, [
            "click 4 original=4", "click 304 original=304",
            *(f"click {i} marker=p0 305..311 tokens={{84}} inner=[]" for i in range(305, 309)),
            "click 309 original=311", "click 310 original=312", "click 311 original=313",
            "click 312 original=314", "click 403 original=405",
            *(f"click {i} marker=p2 406..411 tokens={{119}} inner=[]" for i in range(404, 408)),
            "click 408 original=411", "click 409 original=412",
        ])

    def test_original_bytes_and_inverse_after_file_changes(self):
        raw = b"\xef\xbb\xbf" + DEMO.replace(b"\n", b"\r\n")
        self.path.write_bytes(raw)
        output = self.inspect()
        self.assertEqual(output, self.inspect())
        rows = re.findall(r'^#(\d+) (\d+)\.\.(\d+) (\w+) (.+)$', output, re.M)
        self.assertEqual([int(i) for i, *_ in rows], list(range(122)))
        for _, a, b, _, spelling in rows:
            self.assertEqual(raw[int(a):int(b)].decode(), spelling[1:-1].replace(r'\"', '"'))
        at = raw.index(b'a++~') + 1
        end = raw.index(b'80);') + 4
        self.assertIn(f'Infix(Left) precedence=80 active-from={end}', output)
        with subprocess.Popen([BINARY, "sample", self.path, "-"], stdin=subprocess.PIPE,
                              stdout=subprocess.PIPE, text=True) as proc:
            for line in proc.stdout:
                if line.startswith("Enter "):
                    break
            self.path.write_bytes(b"import changed;")
            answer, _ = proc.communicate(f"{at+1}..{at+2}\n#84\n?inspect\n?absent\n", timeout=10)
        self.assertEqual(proc.returncode, 0)
        self.assertEqual(answer.count(f'#84 {at}..{at+2} UserSymbol "++"'), 2)
        self.assertEqual(answer.count("\n#"), 2)
        self.assertIn('line 13 "set second = a++~b!++c;"', answer)
        self.assertIn("no final token", answer)
        self.assertIn("no source match", answer)
        self.assertIn("without imports", self.inspect(ok=False))

    def test_collected_without_matching_functor_or_metadata(self):
        self.path.write_bytes(b'infix_operator("++", left, 20);\n' + DEMO.split(b'set first')[0] +
                              b'prefix_operator("++", 99); infix_operator("++", right, 999); set t = a++b;')
        report = self.inspect("=++")
        self.assertEqual(report.count("listed=false"), 2)
        self.assertEqual(report.count("missing metadata"), 1)
        self.assertEqual(report.count('parser input "++"'), 1)
        self.assertIn("    NonAssociative precedence=64", report)
        self.assertNotIn("available Infix(Left)", report)
        self.assertNotIn("available Prefix", report)

    def test_context_shadow_and_recovery(self):
        self.path.write_bytes(b'@[label("a::++")]\nset z = a++b;')
        report = self.inspect()
        self.assertIn("StringRequired visible=[] binding=false\n  AnnotationArgument", report)
        self.assertEqual(report.count('ErrorRecovery "+"'), 2)
        self.assertIn("lex Lexer(NoValidTokenCandidate)", report)
        self.assertIn("parse UnexpectedErrorToken", report)
        self.assertNotIn("InfixExpression", report)
        self.path.write_bytes(b'definition let x be set; func Next: succ(x) -> set equals x; end;\n'
                              b'definition let succ be set; func Copy: copy(succ) -> set equals succ; end;\n'
                              b'set z = succ(a);')
        report = self.inspect("=succ")
        self.assertRegex(report, r'Identifier "succ"\n  .*visible=\["sample.demo#local:0:succ"\] binding=true')
        self.assertRegex(report, r'UserSymbol "succ"\n  .*binding=false\n  PathSegment')
        self.assertIn("parse MalformedTypeExpression", report)

    def test_dangling_operator_does_not_hide_later_uses(self):
        self.path.write_bytes(DEMO + b'set bad = a++~; set other = a++ ~; set good = a++b;')
        report = self.inspect("?a++~;")
        self.assertIn("parse DanglingOperator", report)
        self.assertIn('UserSymbol "++~"', report)
        self.assertIn("no direct grammar parent", report)
        self.assertNotIn("InfixExpression", report)
        self.assertRegex(self.inspect("?a++ ~;"), r'ErrorRecovery (\d+)\.\.\1 ""')
        self.assertIn("    Left precedence=80", self.inspect("?good = a++b"))

    def test_same_spelling_retains_both_candidates(self):
        self.path.write_bytes(b'definition let x,y be set; func Join: x ++ y -> set equals x; '
                              b'func Next: ++ x -> set equals x; end; '
                              b'prefix_operator("++", 91); set g = ++a;')
        report = self.inspect("?++a")
        self.assertIn('visible=["sample.demo#local:0:++", "sample.demo#local:1:++"]', report)
        self.assertIn("PrefixExpression", report)
        self.assertIn("    precedence=91", report)
        self.assertNotIn("InfixExpression", report)

    def test_refusals(self):
        self.assertIn("invalid original byte range", self.inspect("4..1", ok=False))
        self.assertIn("invalid original byte range", self.inspect("0..999", ok=False))
        self.assertIn("unknown token index", self.inspect("#122", ok=False))
        self.path.write_bytes(b"import reader;")
        self.assertIn("without imports", self.inspect(ok=False))
        self.path.write_bytes(b"set x = a; import reader;")
        self.assertIn("import outside", self.inspect(ok=False))


if __name__ == "__main__":
    unittest.main()
