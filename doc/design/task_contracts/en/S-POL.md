# Task S-POL: Scoped effective verification policy
Canonical language: English; [Japanese pointer](../ja/S-POL.md).
Full tier. Owner: [mizar-build](../../mizar-build/en/00.crate_plan.md).
Consumers/owners: [Driver](../../mizar-driver/en/00.crate_plan.md),
[Proof](../../mizar-proof/en/00.crate_plan.md). Dependency: [S-PKG](S-PKG.md).

Apply [§23.0–4](../../../spec/en/23.package_management_and_build_system.md),
[§20.9.2](../../../spec/en/20.algorithm_and_verification.md#2092-by-computation-proof-step)
and [Q2-5](../../spec_phase4_19a_decisions.md). Resolve the effective-policy
source gap and obsolete replay authority (18E-POLICY-01, 18F-003).
Use the existing [Cargo reader](../../mizar-build/en/planner.md#cargo-package-identity),
protected current native source reconstruction and
[Proof policy](../../mizar-proof/en/policy.md). No specification or corpus change.
Build reads typed package/workspace base and named-profile settings from
Cargo metadata with locked package identities. Workspace settings apply only
to members, not external dependencies. Preserve minima separately by scope.
Driver selects an explicit verification profile, default dev; publish/release
force independent evidence. Reject unresolved profiles. BuildProfile and Cargo
optimization profiles remain separate. OR applicable workspace, package,
profile and consumer minima; false never weakens true. Resolve optional_checks
independently: consumer over package over workspace over false; within each
scope the selected profile overrides its base optional_checks value.
Resolve targets from freshly checked public/exported theorem owners through
the existing protected native source producer. An explicit selection uses exact
symbol identities; module expansion uses all its exported owners. Reject empty,
missing, ambiguous, private and unsupported targets. Package requests require
complete expansion, never a partial module policy. Bind Cargo identity, source,
target set, scope, profile, minima, optional_checks and allowances to Proof's
fingerprint. Bind Cargo settings/membership to the active session configuration;
recompute them at resolution/admission/reuse, rejecting stale or weaker caller
policy. A fingerprint is not currentness or proof authority.
Validate the exact assumptions.allow schema, duplicates and field types.
Reject every nonempty allowance at resolution until canonical admitted claim
identity and dependency-sensitive fingerprints exist; dependency approvals
never authorize the consumer. Reject obsolete exact-profile/public replay
settings at the Cargo policy intake. Preserve historical manifest transport
fixtures; retire their live replay-policy documentation.

S-CLAIM owns actual guarantee-specific transitive closure, approval admission,
conditional disclosure and artifact claim publication. This unit grants none.
Software entry/contract targets without a genuine producer are unsupported;
strict publish checks supported mathematical targets. No runtime execution,
local evidence weakening, trust expansion, cache format or coverage promotion.
Test matrix, cap six groups, using existing real Cargo and native-source fixtures:
1. Defaults, Booleans, profile schema, retired switches and malformed fields.
2. Scoped workspace/package/consumer minima, false/true conflicts, strict minima
   and absence of dependency approval inheritance.
3. Genuine exported targets and private/missing/ambiguous/unsupported refusal;
   complete module/package selection; stale Cargo/source/session refusal.
4. Independent optional_checks defaults and precedence under dev/strict policy.
5. Empty allowances pass; malformed, duplicate, stale/unresolved nonempty refuse.
6. Deterministic fingerprint/reuse changes and weaker-caller refusal; genuine
   Kernel evidence passes, inadequate strict evidence refuses.

Require independent intent, dedicated soundness, sufficiency, implementation,
volume, consistency and final reviews. Run fmt, workspace Clippy, both policy
lints, Build, Proof, affected Driver/cache and verifier/evidence matrices,
real source E2E and full cargo test (policy/identity trigger), jobs four.
Exit when all supported settings reach Proof with exact targets and identity,
and unavailable semantic producers refuse. Chapters 20/23 remain partial.
