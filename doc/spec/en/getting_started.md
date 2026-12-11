# Getting Started

> Canonical language: English. Japanese companion: [../ja/getting_started.md](../ja/getting_started.md).

This guide introduces the language specification under revision, not a claim that the current implementation supports the entire design. For installation and current development commands use the repository [README](../../../README.md); those commands build the development system, not every example below.

## 1. Mathematical declarations
Start with typed bindings, mathematical definitions and proof statements. A functor denotes a mathematical object; a predicate forms a formula. Use explicit types and actual proof references. The following simple reflexivity statement is a schematic first example.


```mizar
theorem Reflexive:
  for x being object holds x = x
proof
  let x be object;
  thus x = x;
end;
```

Read [Chapters 3–4](./03.type_system.md), [13–16](./13.term_expression.md). A typed proof let needs independently admitted inhabitation; guarded universal quantification itself does not. For potentially empty guards use the object/assume/reconsider pattern in the samples.

## 2. Defining types and reusing mathematical results
Use Structures, attributes, Modes and transparent type aliases for mathematical modeling. A type alias is not a new constructor. Select explicit views with qua as needed; a changing view or storage conversion is not a mere equality. See [Chapters 5–8](./05.structures.md) and [18–19](./18.templates.md). Declare import dependencies explicitly, and use qualified names if notation conflicts.

## 3. Executable Algorithms
Algorithms have mandatory result types, immutable inputs, initialized local variables and explicit returns. State mathematical requires and ensures, independently of the Rust implementation. The keyword terminating requires an all-execution normal-return guarantee on the admitted domain, not just finite progress. See [Chapter 20](./20.algorithm_and_verification.md) and the [samples](./sample_codes.md).


```mizar
definition
  let n be Nat;
  terminating algorithm identity_nat(n) -> Nat
    ensures result = n
  do
    return n;
  end;
end;
```

Execution requires admitted arithmetic/types and representation and implementation correspondence. Pure mathematical use need not compile native dependencies.

## 4. Computation proofs and trust
Use by computation with explicit calls and optional evidence:true; attached ensures recipes require run. A checker can establish a proposition without certifying the generator's actual return path. Proof evidence, assumptions and runtime checks are separate.

You may combine ordinary citations and computation references, but an explicitly requested failed or incomplete computation rejects that justification even if other cited facts suffice. A successful admitted but unused computation is allowed (Chapters 16, 20).


```toml
[package.metadata.mizar]
proof_evidence = false
optional_checks = false

[package.metadata.mizar.profile.publish]
proof_evidence = true

[package.metadata.mizar.profile.release]
proof_evidence = true
```

Cargo handles native build and dependency resolution; the verifier handles mathematical module resolution and proof policy. Use dev for development, publish for mathematical publication verification, release for software pre-release verification. Strict profiles require independent evidence for the actual relied-on closure, including SAT; optional_checks is ordinary runtime policy. Exact CLI/profile selection is not yet frozen. See [Chapters 20–23](./20.algorithm_and_verification.md).

## 5. Reflection and Rust interoperability
Raw expr supports structural manipulation without a meaning assertion. Semantic expr of T adds complete interpretation/context indices; val is proof/ghost-only. Do not use raw equality as a proof of denotation equality. Reflection support is staged; examples remain design controls. For Rust, use admitted Native Binding and Representation Mapping through Cargo metadata; external effects belong to the host. See [Chapter 13](./13.term_expression.md), [Chapter 20](./20.algorithm_and_verification.md), [Chapter 23](./23.package_management_and_build_system.md).

For otherwise-unbound semantic inputs, `let p,q be expr of Real;` shares one environment group G; two separate let statements allow independent groups. Logical `for`/`ex` use the same quantifier-unit rule, and proof let inherits the quantified group. This does not equate interpretation tables or implicitly merge distinct fixed contexts. Use `val (p.x)` for a compound operand, `(val p).x` to select from the denotation. See Chapters 13–16 and §20.5.3.

## Where to read next
Use the [chapter index](./00.index.md), [grammar summary](./appendix_a.grammar_summary.md), [precedence guide](./appendix_b.operator_precedence.md), [glossary](./appendix_c.glossary.md), [coding recommendations](./appendix_d.recommended_coding_rules.md) and [annotation reference](./appendix_e.annotation_quick_reference.md). The guide, examples and combined grammar require Phase 3 validation; do not treat them as parser-tested or independently proved programs.
