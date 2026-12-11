# Sample Codes

> Canonical language: English. Japanese companion: [../ja/sample_codes.md](../ja/sample_codes.md).

The following are specification design controls, not tested library modules. Each assumes the named types, mathematical operations, representations and required lemmas have been admitted and imported. Omitted proof obligations remain obligations; no implicit proof is claimed. For the learning sequence see [Getting Started](./getting_started.md). The [previous algebra/library sketches](https://github.com/aabaa/mizar-evo/blob/f227197a59c81bd0f31488962e2e4dc6ff0c6541/doc/spec/en/sample_codes.md) are retained in Git history as migration material, not current examples.

## 1. Mathematical definition and proof
A mathematical functor is not an executable procedure. The equality follows from the admitted definition and arithmetic facts.


```mizar
definition
  let n be Nat;
  func DoubleDef: Double(n) -> Nat equals n+n;
end;

theorem DoubleZero:
  Double(0) = 0 by DoubleDef;
```

## 2. Structures and dependent type aliases


```mizar
definition
  struct Point where
    field x -> Integer;
    field y -> Integer;
  end;

  struct ColoredPoint where
    field x -> Integer;
    field y -> Integer;
    field color -> Nat;
  end;
  inherit ColoredPoint extends Point;
end;
```

The inheritance correspondence must be established; do not infer same-value identity from the shared field names. For an admitted ColoredPoint c, c qua Point selects the admitted view; c.Point or the Point of c explicitly constructs the reduct. A typed Algorithm binding uses the actual normalized stored aggregate (§20.1.2).


```mizar
definition
  let G be Group;
  public type Elem[G] = Element of G;
  type E = Element of G;
  let x be E;

  func IdentityDef: identity_value(x) -> E equals x;
end;
```

Group and its Element correspondence are illustrative library declarations. A definition-local alias is lexical; an explicit public alias must name every externally supplied dependency. Public type Bad = Element of G without G in its declared interface is rejected. No separate existence proof merely for the alias.
## 3. Algorithm and exact computation evidence


```mizar
definition
  let n be Nat;
  terminating algorithm double_nat(n) -> Nat
    ensures result = Double(n)
  do
    return n+n;
  end;
end;

theorem DoubleThree: Double(3) = 6
  by computation(double_nat(3), evidence: true);
```

The contract needs a static proof. The theorem uses the concrete result with adequate independent evidence, or a direct ordinary proof of the exact target. It does not define Double by executing double_nat.


```mizar
definition
  let n be Nat;
  terminating algorithm count_to(n) -> Nat
    ensures result = n
  do
    var cnt := 0 be Nat;
    for i = 1 to n do
      invariant cnt <= n;
      invariant i >= 1;
      invariant cnt = i - 1;
      cnt := cnt+1;
    end;
    return cnt;
  end;
end;
```

The first invariant concerns boundary state; the i-dependent ones concern actual entries. For n=0 there is no loop index. No synthetic exhausted i is used.
## 4. Generic Algorithm


```mizar
definition
  let T be type;
  let x be T;
  terminating algorithm identity[T](x) -> T
    ensures result = x
  do
    return x;
  end;
end;
```

The exact admitted type, representation and storage laws determine what may be executed. Do not infer an arbitrary type's inhabitation or executable representation from the type formal alone. Algorithm actuals supplied as Template parameters are explicit declaration references (§18.8.4).
## 5. Guarded logical quantification


```mizar
theorem Guarded:
  for x being object st x is T holds P(x)
proof
  let x be object;
  assume A1: x is T;
  reconsider y = x as T by A1;
  thus thesis by ...;
end;
```

This is a proof skeleton, with schematic T, P and omitted final proof. The object-level binding can be admitted without an inhabitant of T; the justified reconsider uses the actual x and its guard. No vacuous premise supplies a detached typed witness.
## 6. Reflection


```mizar
definition
  let p, q be expr;
  algorithm expr_or(p,q) -> expr
  do
    return p or q;
  end;
end;
```

The raw logical head constructs data; a raw operand need not be a formula. A schematic raw NNF branch:


```mizar
case not (p & q) do
  return (not p) or (not q);
end;
```

For CNF/NNF prove syntax well-formedness and equivalence under atom assignments; first-order transformations require their own model/signature conditions. For an admitted semantic group:


```mizar
definition
  let p, q be expr of Real;
  algorithm expr_add(p,q) -> expr of Real
  do
    return p+q;
  end;
end;
```

The result uses the declared common G (one parameter-declaring let) and compatible extension I, with fixed real addition correspondence and exact result guard. Different G requires explicit prior correspondence. The following schematic declarations instead allow independently bound G values, which need not be unequal:

```mizar
let p be expr of Real;
let q be expr of Real;
```

A structural comparison may use independently indexed values (or raw expr); a semantic combination requires the applicable shared context or explicit correspondence. With `type E = expr of Real;`, the open group is bound like the expanded RHS: `let p,q be E;` shares G, while separate let statements do not require equality. Already fixed dependencies are preserved. For the corresponding `for` quantifiers and proof introductions, see Chapters 14–16. These are schematic binding controls, not tested complete modules.

The symbolic derivative product branch inside the admitted Binder match is:


```mizar
case p * q do
  const fp := (x |-> p) as expr;
  const fq := (x |-> q) as expr;
  const dp := expr_differentiate(fp);
  const dq := expr_differentiate(fq);
  return x |-> (dp.x * q + p * dq.x);
end;
```

Here x is the captured complete Binder head and p,q are fresh captures; reconstruction retains C and the actual domain. All recursive inputs, output meaning, and the product law must be proved. See §20.12 for details. These are staged Reflection design examples.
## 7. Proof and runtime policy

Ordinary proof references can be mixed, for example `thus P by A1, computation(f(x)), A2;` (all names schematic). Every explicit computation must be admitted; if it fails, is incomplete or lacks required evidence, the justification is rejected even if A1 and A2 suffice. An admitted but unused computation is allowed.

The following clauses are independent alternatives, not one Algorithm:


```mizar
ensures Q
ensures Q by computation(check_q(result), run: mandatory)
ensures Q by computation(check_q(result), run: optional)
ensures Q by computation(check_q(result), run: certificate_only)
unsafe ensures Q
unsafe ensures Q by computation(check_q(result), run: optional)
unsafe ensures Q by computation(check_q(result), run: certificate_only)
```

Q and check_q are schematic. The whole-clause acceptance proof is mandatory for an attached recipe, while run determines the runtime check; evidence determines the minimum independent proof evidence. Invalid contexts include absent run on an attachment, duplicate options, unsafe mandatory and run in an ordinary proof.


```toml
[package.metadata.mizar]
proof_evidence = false
optional_checks = false

[package.metadata.mizar.profile.publish]
proof_evidence = true

[package.metadata.mizar.profile.release]
proof_evidence = true
```

This is the agreed configuration direction; exact profile selection and metadata validation are implementation contracts. A strict consumer checks actual dependencies, including independent SAT evidence, not a local proof status label.
## 8. Rust mapping and diagnostics


```toml
[[package.metadata.mizar.representation]]
type = "geometry.Point"
rust = "geometry::Point"
new = "crate::adapters::new_point"

[package.metadata.mizar.representation.get]
x = "crate::adapters::get_x"
y = "crate::adapters::get_y"

[package.metadata.mizar.representation.set]
x = "crate::adapters::set_x"
y = "crate::adapters::set_y"
```

Adapter paths and Rust types are illustrative. Establish new/get/set correspondence and the complete guard, stable read lifetimes and value-preserving move/Clone; do not infer mathematical correctness from Rust types. Mathematical requires is the caller's responsibility; safe API safety remains the provider's obligation.


```mizar
@show_type(double_nat(3))
@eval(double_nat(3))
```

Diagnostics do not establish proof facts. See [Appendix E](./appendix_e.annotation_quick_reference.md). All snippets require parser, proof and executable/library validation before publication as tested examples.
