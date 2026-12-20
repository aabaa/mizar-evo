# Algorithm results and external declarations (AC1 and AC2)

[Issue #232](https://github.com/aabaa/mizar-evo/issues/232) investigation at
[13a4d84d](https://github.com/aabaa/mizar-evo/commit/13a4d84d3bfcbd1faf5b3bce97b137a4a5d911a9).
The [Owner directive](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7880179993)
and [Formal handover](https://github.com/aabaa/mizar-evo-formal/issues/60#issuecomment-7880180149)
retain Chapter 20. This extends the [AB1 survey](https://github.com/aabaa/mizar-evo/issues/226#issuecomment-7879541114)
with source probes. All file and line references use that revision.

**Two syntax errors pass parsing.** Omitting the entire result annotation and writing
a bare return both reach Checker. The tested paths reject both. An empty object body
gets further, to a control-flow error. A legal external signature fails earlier than
Checker, with one lexical and four syntax diagnostics. No forbidden execution or
certification was observed. This investigation changes no behavior or coverage status.

## Expected decisions and smallest proposed changes

[Chapter 20](../spec/en/20.algorithm_and_verification.md) lines 109–125, 317,
470–488, 1054–1081, 1147–1150 and 1330–1356 distinguish grammar, formation and
normal continuation. [Chapter 22](../spec/en/22.error_handling_and_diagnostics.md)
lines 57, 264–270, 781–791, 1109–1111 and 1168–1171 give diagnostic families.
Proposed syntax wording below identifies the missing part. Public code adoption is separate.

| Construct | Expected acceptance or first diagnostic | Minimal proposal and owner |
| --- | --- | --- |
| Typed valued return, including `()` | Parse. Check the actual normalized result and every applicable obligation. Zero inputs are legal. | Keep the syntax. Retain refusals outside supported semantic profiles. |
| AC1-a, no arrow | Syntax error at the next token, expected `->` and result type | In mizar-parser report the missing annotation, insert a zero-width missing type and leave clauses, `do` or `;` untouched. Never infer void. |
| Arrow then `do` | Syntax error, expected Algorithm return type | Existing missing-type recovery fits. Preserve it, including before a declaration terminator. |
| AC1-b, `return;` | Syntax error, expected a return value, even in dead code | In mizar-parser require the existing contextual RHS. On absence diagnose and insert a missing operand before normal semicolon handling. Preserve formula, reflection and justification parsing. |
| AC1-c, open normal exit | Parse. Reject reachable fallthrough during flow verification with E0501 `algorithm.missing_return`. | Keep Checker restrictions and Core's error exit. Report the specific flow failure where established, including recognized empty bodies. Preserve generic unsupported errors for unclassified shapes. No token-level last-return rule. |
| AC2, complete header then `;` | Accept an external interface without a body or body flow. Reject a header measure. | Align lexical scope and recovery stacks with the declaration terminator. In mizar-parser omit the body child only at this boundary. Preserve the real semicolon and any header errors. Check the external signature and reject `decreasing` before admission. |
| Statement instead of `do` | Syntax error, expected `do` | Keep the broken-body diagnostic and statement recovery. Never retry as external. |
| External execution or body plus Binding | Reject missing or invalid required conformance (E0504). Reject any Binding on a body. | Keep the build refusal. A separately supported external interface must remain ineligible for execution until Chapter 23 admission. |

## Measured source matrix

Each of 31 cases ran alone and with a second definition after one space (**+**).
Each variant used identical ASCII text with one trailing LF across all layers.
The common source is `definition let a be T; algorithm f(a)TAIL end;`. Substitute
`Boolean`, `object` or `set` for T in both places (B, O, S respectively).
Prefix B (including Z) with `import base.boolean; `. TAIL includes one leading space except
where punctuation directly follows a header. The suffix is exactly
`definition let b be set; algorithm g(b) -> set do return b; end; end;`.

**Reading the table.** Spans are zero-based half-open offsets of the first
`AlgorithmDefinition`, including its own semicolon, unchanged by +. A clean
parse has no diagnostics or recovery nodes. Every + retained the complete separate
block, `g` and its valued return except C, which lost the entire tree.
The columns give the first stop or furthest success **alone**, in B/O/S order.
The + and Binding rules below apply to every row. No row obtained Binding eligibility.

| ID and input tail or variation | Span | Parser and recovery | Direct path | Driver without Binding |
| --- | --- | --- | --- | --- |
| B/O/S `-> T do return a; end;` | [50,93) / [28,70) / [25,64) | Clean, valued return | B validated and emitted Rust text / O generated zero postcondition VCs / S stopped at VC profile P | B stopped at H / O at K / S emitted Rust text |
| Z, B without `let`, `algorithm f() -> Boolean do return true; end;` | [32,77) | Clean, empty parameters | K | K |
| BA/OA/SA `do return a; end;` | [50,82) / [28,60) / [25,57) | Clean, no arrow or type child | K | K |
| BT/OT/ST `-> do return a; end;` | [50,85) / [28,63) / [25,60) | T at 68 / 46 / 43 | R | R |
| BR/OR/SR `-> T do return; end;` | [50,91) / [28,68) / [25,62) | Clean, only keyword and semicolon | K | K |
| BF/OF/SF `-> T do end;` | [50,83) / [28,60) / [25,54) | Clean, empty list at 79 / 56 / 50 | K / F / K | K |
| BI, B body `do if a = false do return a; end; end;` | [50,114) | Clean, no else | K | K |
| OG/OI, O body `do if not a = a do return a; end; end;` / omit `not ` | [28,91) / [28,87) | Clean, no else | F for both | K |
| BX/OX/SX `-> T;` | [50,76) / [28,53) / [25,47) | X at 75 / 52 / 46 | R | R |
| BD/OD/SD `-> T return a; end;` | [50,90) / [28,67) / [25,61) | D at 76 / 53 / 47 | R | R |
| E, O with `terminating algorithm f(a) -> object ensures result = a do return a; end;` | [28,101) | Clean | One open AlgorithmPostcondition VC | J |
| XE, E ending at `ensures result = a;` | [28,84) | X at 83, clause retained | R | R |
| XM, S ending at `-> set decreasing 0;` | [25,60) | X at 59, measure retained | R | R |
| XH, SX with ` algorithm h(a) -> set do return a; end;` before the outer ` end;` | [25,47) | X at 46, sibling h intact [48,87) | R | R |
| V, `definition algorithm f() do return; end; end;` | [11,40) | Clean, both omissions | K | K |
| C, V followed by ` claim f do theorem T: thesis; end;` | No AST | Fatal at [76,79), no recovery node or surviving declaration | Resolver `missing source witness` | R (frontend diagnostics) |

**Exact frontend observations** use the diagnostic offsets in the table.

- **T** emits `malformed_type_expression` (“expected algorithm return type”) on
  `do` and inserts `ErrorRecovery(MissingTypeExpression)` at its start. The real body starts there.
- **D** emits only `malformed_formula_expression` (“expected `do` before algorithm body”)
  on `return`. The body consumes `return a; end` with no opener, no recovery node.
- **X** first reports lexical `ScopeSkeleton(MissingEnd)` (“missing `end` for lexical scope block”)
  at the start of `definition` (21 for BX, otherwise 0). On the header semicolon, Parser reports D's message and “expected algorithm statement” (both
  `malformed_formula_expression`), then `missing_end` (“expected `end` for block”). A zero-width `AlgorithmBody` contains an empty statement list and
  `ErrorRecovery(MissingEnd)` there. The header consumes its own semicolon. The outer block retains its real `end;`. A second `missing_end` (“missing `end` for
  `definition` block”) and root recovery `MissingEnd` occur at the last token's end (BX/OX/SX/XE/XM/XH alone at 81/58/52/89/65/92, with + at 151/128/122/159/135/162).
- **C** emits only `unrecoverable_input` (“`end` has no matching block opener”) on the
  final claim `end`. Block recovery stops before module parsing.

**Stage key and variants.** R means Resolver intake rejects `frontend.[…]` containing
the diagnostics above. Direct edition-bound lowering returns `invalid edition-bound frontend`
except for C. K means Checker `algorithms.unsupported_source_types`, J means Checker
`subset.source.unsupported_or_inconsistent`. F is Core CFG `MissingReturnOrFail` on
the Algorithm span after successful checking and lowering. P is the object postcondition generator's `algorithms.postcondition.unsupported_core`. H is driver
`expected computation theorems` after Boolean validation. Every diagnosed + has the same
stops as alone. Every clean + resolves both names and stops at K directly, including the
positive controls. The driver gives K for clean + except E+ (J) and S+ (Rust emission).

**Binding and execution for every row.** Adding only `[[package.metadata.mizar.binding]]`
with `algorithm = "sample.f"` and `rust = "crate::unapproved"` stopped all 62 variants
at driver `invalid member inputs` before source intake, including S and SX. Without
metadata only S and S+ passed driver check. Neither used a Binding. These probes
requested no native build, execution, Kernel check or certification. Positive admission
of a conforming Binding remains untested because this driver rejects the metadata itself.

## How to reproduce and interpret the measurements

Use a scratch edition-2026 Cargo package `probe` (toolchain `=0.1.0`, empty
`src/lib.rs`, one `src/sample.miz`, offline lockfile). B and Z depend on
`tests/fixtures/x-base2026/foundation` as `base`. Build `cargo build --locked -p mizar-driver --bin cargo-mizar`.
Run `cargo-mizar mizar check --offline --locked` in each package, with and without metadata.
For the direct observation, follow `crates/mizar-test/tests/boolean_validation.rs:23–80,169–240,316–369`
on the same file. Inspect diagnostics and AST before attempting edition-bound lowering,
including on errors. Collect shells, symbols and the neutral typed projection. Use the
Boolean checker with the real foundation or the ordinary source checker, then lower Core
and inspect CFG diagnostics. Stop there on error. Otherwise request Boolean validation
and direct `emit_boolean(false,false)` or `generate_source_algorithm_postconditions`
with schema strings `probe`. Direct emission is separate from driver H.
Existing fixtures below were read only.

## Static evidence and regression impact

Crate names below stand for `crates/mizar-<crate>/src/`, e.g. Parser means `crates/mizar-parser/src/`.

- **AC1-a.** Parser `module.rs:5805–5817,5852–5869,5615–5657` permits empty parameters,
  checks the type only after an arrow and always parses a body. Lines 13760–13775 and
  13962–13968 supply the T diagnostic and missing node. Checker `type_checker.rs:1253–1269,1348–1368,1644–1675,1769–1791`
  requires a parameter declaration, one selected input, arrow, type and body in the ordinary unary profiles. This explains Z's unrelated profile limit. Lines 1498–1559
  and 3037–3040 constrain extra items to particular shapes, so + can mask an earlier omission.
- **AC1-b.** Parser `module.rs:6564–6609,7493–7522` skips the RHS at a semicolon and
  consumes it normally. Reuse the missing-term mechanism at 14007–14015 without narrowing the contextual RHS. Checker `type_checker.rs:1858–1869,2160–2191,2400–2410`
  requires a valued return for set identity, checks Boolean terminal branches and destructures return operands. Keep these defenses on lower inputs.
- **AC1-c.** Boolean and set checks already exclude the tested gaps.
  Object checking without a flat contract can leave an empty list or one-sided branch (`type_checker.rs:1869–1894,2120–2162`). Core `elaborator.rs:18047–18067,18197–18208`
  lowers statements. Core `control_flow.rs:1279–1329` terminates a reachable open value exit with an error and reserves implicit return for absent results. This
  correctly catches OF and OG. OI's false edge is logically impossible, but this
  structural check supplies no proof. Only proved unreachability can
  discharge a residual exit. Keep semantic failure and partial divergence separate.
  The test runner's static route maps unexpected flow diagnostics generically
  (`test/runner.rs:4400–4425`). No public E0501 was observed.
- **AC2.** Lexer `scope_skeleton.rs:190–199,277–296,377–389,454–467` opens a frame
  at `algorithm` and attaches `do`. Parser `sync.rs:119–137` also counts every Algorithm
  as a block before parsing (`grammar.rs:52–68,121–135`, `recovery.rs:68–125`). Both scans
  charge the enclosing end to the external Algorithm. Track pending headers through
  balanced delimiters and clauses, retiring the pending frame at a genuine header
  terminator. A statement starter in a damaged body must keep its block. Parser
  `module.rs:5634–5646,5679–5730,5901–5945,5954–6031,14403–14422` explains the
  empty synthetic body and the unconsumed semicolon. Lines 3146–3186 retain siblings. Lines 13796–13815 and 13986–13996 supply the diagnostics and missing end.
  Coordinate all three decisions. Changing the `do` diagnostic alone leaves both stack errors. Preserve unsupported-profile refusal downstream until an explicit
  external signature can be handled without manufacturing an empty implementation.
- **Resolver and driver.** Resolve `imports/interface.rs:118–146,528–562` stops on
  frontend diagnostics before publication. Direct `resolved_ast.rs:676–710` requires
  the witness and rejects diagnostics and recovered nodes. Driver `bin/cargo-mizar.rs:1378–1402,1531–1549,1577–1608,1661–1743`
  selects Boolean validation or set transfers. Core `elaborator.rs:17138–17148` first
  calls Checker `source_sequent.rs:1002–1047,1058–1075,1107–1158,1434–1499`.
  Its set/structure profile excludes ordinary object inputs. E's termination prefix
  also fails its token shape (lines 127–129,185–199). The driver can handle two
  set blocks. Direct VC `generator.rs:1570–1594,1626–1634,1834–1855` requires object
  guards on ordinary binders. Boolean validation rechecks its source and Core
  (lines 7639–7660,7729–7750). Codegen `lib.rs:848–861` requires runtime context.
- **Binding for all four points.** Build `planner.rs:827–859` refuses binding,
  representation and export metadata in the selected runtime hash. Driver
  `bin/cargo-mizar.rs:1272–1285,1224–1254` requires that hash and separates check
  from native build. No Binding can repair AC1 errors. For AC2 preserve the unique
  body-less owner, no duplicate or body combination, exact representation, effect,
  safety and executable correspondence. Require distinct E2 contract and applicable
  E4 termination evidence or explicit permitted assumptions, and appropriate E5
  evidence for a relied-on return. Neither signature nor Binding proves a guarantee
  (Chapter 20 lines 943, 1300–1324 and [Chapter 23](../spec/en/23.package_management_and_build_system.md)
  lines 178–191, 324–334).
- **Old void path.** Lexer `tests/shell.rs:73–104` expects identifier `claim`.
  Even a reserved legacy token enters recovery (Parser `module.rs:177–191`).
  Checker `type_checker.rs:1532–1638` requires a matching public nullary void
  Algorithm, bare return and subsequent `ClaimBlockItem` with a theorem. Core
  `elaborator.rs:18599–18620,20321–20349` and VC `generator.rs:1225–1263,1306–1336`
  retain a special no-result theorem path. Neither V nor C enters it. Keep it
  inaccessible from current syntax, including recovered trees. Do not infer execution
  from internal `Return(None)`. The actual `tests/miz/pass/algorithms/pass_proof_verification_claim_block_theorem_001.miz:1–5`
  is theorem-only despite its name (adjacent expectation lines 5–16 and
  `test/runner/proof_verification.rs:588–602,962–980`).

### Regression scope for a separately authorized fix

- Preserve all pairs above, exact termination and following-item ownership, nested
  blocks, malformed headers, missing semicolons, multiple externals, and real
  unreachable, fail and divergent paths. Keep Binding-negative tests separate
  from syntax and add conformance, duplicate and mismatched-owner controls at admission.
- Review `tests/miz/pass/parser/pass_parser_*_001.miz` cases `algorithms_claims` (14–17),
  `algorithm_fail_bare` (2–17), `algorithm_verification` (23–31) and `annotations` (27)
  for obsolete omissions. Preserve their independent coverage with well-formed controls
  and separate negative cases. Check the corresponding Parser `module/tests/parser_parses.rs:4727–4738,4802–4836,5207–5241`
  and recovery tests `module/tests/parser_recovers.rs:3406–3420,3557–3568,3715–3728`.
- Recheck diagnostic ordering in `tests/miz/fail/parser/fail_parser_*_001.miz` cases
  `algorithms_claims_recovery` (2–10), `algorithm_control_flow_recovery` (2),
  `algorithm_fail_semicolon` (2–12), `algorithm_fail_placement` (3–5),
  `algorithm_verification_recovery` (2–31), `annotations_recovery` (8) and
  `recovery_consolidation` (8). Preserve the original failure reasons.
- `crates/mizar-test/tests/boolean_validation.rs:271–314` currently unwraps frontend setup for `tests/fixtures/a-bool/{identity,void,bare,fallthrough,branch-gap}.miz`
  (respectively 2–10, 2–9, 2–10, 2–9 and 2–12). Split earlier syntax failures from continuing Checker controls.
  Preserve object error precedence for `tests/miz/pass/algorithms/pass_proof_verification_algorithm_ensures_return_001.miz`
  (lines 1–8) and bare-return mutations in `test/runner/proof_verification/term_proof_tests/`
  `source_algorithm_return.rs:1753–1773,11850–11882` and `source_algorithm_state.rs:358–376,2622–2638`.
  Keep Core `control_flow.rs:7593–7606,7677–7700` value/void controls. Preserve each independent rejection check.
