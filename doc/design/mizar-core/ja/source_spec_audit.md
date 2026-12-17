# Source/Spec Correspondence Audit: mizar-core

> 正本は英語です。英語版:
> [../en/source_spec_audit.md](../en/source_spec_audit.md)。

Task 22 は task 21 後の public `mizar-core` surface を監査する。この task は
source behavior、public API、`.miz` fixture、expectation、runtime semantics を
変更しない。実装済み public surface がどの仕様、test、guard、明示 deferred row
に対応しているかを記録する。

## Scope And Method

inventory は `crates/mizar-core/src/lib.rs` の現在の `pub mod` export、
`crates/mizar-core/src/*.rs` の top-level public item、crate-local
`dense_id!` / `string_key!` / `table!` macro が生成する public newtype/table
を対象にする。public method は owning public type の下にまとめる。module spec
が builder、table、accessor、lowering、rendering API をその単位で記述している
ためである。

監査対象の module specification:

- [core_ir.md](./core_ir.md)
- [binder_normalization.md](./binder_normalization.md)
- [elaborator.md](./elaborator.md)
- [control_flow.md](./control_flow.md)

Result: 実装済み explicit-payload API について No source/spec drift。public
surface に blocking な `source_undocumented_behavior`、`design_drift`、
`boundary_violation` は残っていない。利用不能な coverage は実装済み挙動として
扱わず、下記の `external_dependency_gap` または `deferred` として分類する。

## Crate Module Exports

`src/lib.rs` は次の public module だけを export する:

- `binder_normalization`
- `control_flow`
- `core_ir`
- `elaborator`
- `source_sequent`

Evidence: `crates/mizar-core/tests/lint_policy.rs` の
`public_semantic_modules_have_owning_specs` がこの list を検査し、crate が frontend
や downstream VC/proof/kernel boundary を越えないことを保つ。さらに本 audit が
各 public module/source/spec path を記録していることも検査する。

## Public Surface Inventory

### `core_ir`

Source: `crates/mizar-core/src/core_ir.rs`。owning spec: `core_ir.md`。

生成される public dense id:

- `CoreItemId`, `CoreTermId`, `CoreFormulaId`, `CoreDefinitionId`,
  `CoreProofId`, `CoreProofNodeId`, `CoreAlgorithmId`,
  `CoreAlgorithmStmtId`, `GeneratedOriginId`, `ObligationSeedId`,
  `CoreDiagnosticId`, `CoreVarId`

生成される public string key:

- `CoreTypePredicate`, `CoreVisibility`, `CoreVarRole`,
  `GeneratedOriginKey`, `CoreProvenanceKey`, `CoreDiagnosticMessageKey`,
  `LocalProofOrProgramPath`, `NormalizedSemanticOrigin`, `CoreLabelRef`,
  `CorePlace`, `GhostEffectKey`

生成される public table:

- `CoreItemTable`, `CoreTermTable`, `CoreFormulaTable`,
  `CoreDefinitionTable`, `CoreProofTable`, `CoreProofNodeTable`,
  `CoreAlgorithmTable`, `CoreAlgorithmStmtTable`, `GeneratedOriginTable`,
  `CoreDiagnosticTable`

literal top-level public item:

- `CoreIr`, `CoreIrParts`, `CoreItem`, `CoreItemKind`, `CoreItemStatus`,
  `CoreTerm`, `CoreTermKind`, `CoreFormula`, `CoreFormulaKind`,
  `CoreBinder`, `CoreDefinitionOwner`, `CoreDefinition`, `DefinitionBody`,
  `GuardedDefinitionBranch`, `DefinitionBranchBody`, `ExpansionPolicy`,
  `CoreProof`, `CoreProofStatus`, `CoreProofNode`, `CoreProofNodeKind`,
  `CoreJustification`, `CoreCitation`, `ProofBranchKind`, `CoreAlgorithm`,
  `CoreContractSet`, `CheckRun`, `CoreRecipe`, `CoreAlgorithmStmt`, `CoreAlgorithmStmtKind`,
  `CoreAlgorithmMatchArm`, `GeneratedOrigin`, `GeneratedOriginKind`,
  `ObligationSeed`, `ObligationSeedCanonicalKey`, `ObligationSeedKind`,
  `ObligationSeedStatus`, `ObligationSeedTable`, `CoreSourceMap`,
  `CoreSourceRef`, `CoreSourceAnchor`, `GeneratedFrom`, `CoreProvenance`,
  `CoreProvenancePhase`, `CoreDiagnostic`, `CoreDiagnosticClass`,
  `CoreDiagnosticSeverity`, `CoreDiagnosticRecovery`, `CoreNodeRef`,
  `CoreIrError`

対応:

| Spec promise | Source evidence | Test evidence | Status |
|---|---|---|---|
| item、term、formula、definition、proof skeleton、algorithm shell、generated origin、obligation seed、source map、diagnostic、validation、deterministic debug text の dense table を持つ backend-neutral `CoreIr` root。 | `src/core_ir.rs` の `CoreIr`, `CoreIrParts`, generated id/table, `ObligationSeedTable`, `CoreIr::try_new`, `CoreIr::debug_text`, validation error。 | `src/core_ir.rs` の module-local unit test、`crates/mizar-core/tests/determinism_suite.rs`。 | explicit public-API fixture について実装済み。 |
| Core term/formula/proof/algorithm shape は failed semantic site を explicit に保持し、proof search、VC generation、kernel checking を行わない。 | `CoreTermKind::Error`, `CoreFormulaKind::Error`, proof status / terminal seed data, algorithm statement shell, `CoreDiagnostic` class/recovery。 | invalid reference、error node、source map、proof/algorithm shell invariant、deterministic rendering の unit test。 | core data layer 内で実装済み。 |
| Definition boundary、generated origin、source/core provenance、obligation seed は explicit かつ deterministic。 | `CoreDefinition`, `GeneratedOrigin`, `ObligationSeed`, `ObligationSeed::canonical_key`, `CoreSourceMap`, `CoreSourceRef`, `CoreProvenance`。 | `src/core_ir.rs` の unit test、`src/control_flow.rs` の obligation-handoff test、determinism integration suite。 | 実装済み。concrete `VcId` と `ObligationAnchor` は downstream。 |
| Public enum は downstream forward-compatible。 | `src/core_ir.rs` の public enum 上の `#[non_exhaustive]`。 | `tests/lint_policy.rs` の `public_core_enums_are_forward_compatible_and_documented`。 | task 21 で guard 済み。 |

### `binder_normalization`

Source: `crates/mizar-core/src/binder_normalization.rs`。owning spec:
`binder_normalization.md`。

top-level public item:

- `BinderResult`, `BoundVar`, `NormalizedVar`, `NormalizedVarClass`,
  `NormalizedVarSort`, `BinderFrame`, `NormalizedBinderEntry`,
  `BinderContext`, `NormalizedTerm`, `NormalizedTermKind`,
  `NormalizedFormula`, `NormalizedFormulaKind`, `GeneratedOriginRecord`,
  `CanonicalTerm`, `CanonicalTermKind`, `CanonicalFormula`,
  `CanonicalFormulaKind`, `CanonicalVar`, `CanonicalBinderEntry`,
  `CanonicalGeneratedOrigin`, `NormalizedTermOrFormula`,
  `SubstitutionTarget`, `SubstitutionReplacement`, `CapturePolicy`,
  `SubstitutionSideConditions`, `FreshnessConfig`,
  `NormalizedTermOrFormulaPath`, `Substitution`, `SubstitutionResult`,
  `SubstitutionOutput`, `FreshnessWitness`, `BinderDiagnostic`,
  `BinderDiagnosticClass`, `DefinitionClosure`, `DefinitionExpansion`,
  `TermBank`, `TermRelation`

public function:

- `recompute_fresh_id`, `shift_term`, `shift_formula`, `open_rec_term`,
  `open_rec_formula_with_term`, `open_rec_formula_with_formula`,
  `close_rec_term`, `close_rec_formula`, `subst_bound_term`,
  `subst_bound_formula`, `apply_substitution_to_term`,
  `apply_substitution_to_formula`, `expand_definition_closure`,
  `normalize_core_term`, `normalize_core_formula`,
  `validate_normalized_term`, `validate_normalized_formula`,
  `canonical_term`, `canonical_formula`, `alpha_equivalent_terms`,
  `alpha_equivalent_formulas`

対応:

| Spec promise | Source evidence | Test evidence | Status |
|---|---|---|---|
| de Bruijn bound index、stable free/schematic/generated id、metadata validation を持つ locally nameless representation。display name は semantics から除外される。 | `NormalizedVar`, `BinderContext`, `BinderFrame`, `NormalizedTerm`, `NormalizedFormula`, validation function。 | task 5-6 の module-local test、determinism suite の guarded-quantifier case。 | 実装済み。 |
| capture-avoiding substitution、shift/open/close、replayable freshness witness、malformed evidence rejection。 | shift/open/close/substitution function、`Substitution`, `FreshnessWitness`, `BinderDiagnostic`。 | `src/binder_normalization.rs` の shadowing、capture、malformed evidence、composition、closure test。 | core public fixture について実装済み。 |
| alpha-equivalence と canonical form は deterministic で source-name independent。 | `CanonicalTerm`, `CanonicalFormula`, canonical / alpha-equivalence function。 | reflexive/symmetric/transitive、idempotence、canonical iff alpha-equivalent test、determinism suite。 | 実装済み。 |
| Kernel replay shape を保つが kernel API は仮造しない。 | freshness witness、definition closure、side-condition data。 | Rust unit test が replayable metadata を検査する。kernel crate 依存はない。 | core-owned shape として実装済み。kernel checking は external。 |
| Public enum は downstream forward-compatible。 | `src/binder_normalization.rs` の public enum 上の `#[non_exhaustive]`。 | `public_core_enums_are_forward_compatible_and_documented`。 | task 21 で guard 済み。 |

### `elaborator`

Source: `crates/mizar-core/src/elaborator.rs`。owning spec: `elaborator.md`。

`normalize_source_membership_proof` は checker が封印した所属証明義務を受け取り、`lower_source_functorial_registration` / `lower_source_existential_registration` は限定された登録ゴールを下げる。境界は [elaborator.md](./elaborator.md) を参照。 `lower_module_set_algorithm` と `lower_linked_set_algorithm` はロックされた set 型 Algorithm を再検査してから下げる。`lower_source_algorithms` は同じ所有者境界で checker が封印した静的 algorithm profile を消費する。 `lower_source_unary_child_call` はその文書の要求のみの境界で限定 `SourceUnaryChildCallRequest` を生成する。
`lower_set_module` は検査した各 Algorithm をソース順に変換し、先頭の数学部分を呼出し側で検証する必要があるかを返す。
`source_registration_formula_payloads` は [registration formula 内容の所有者](./elaborator.md#source-registration-formula-payloads) を参照。
`source_theorem_formula_payloads` は [theorem formula 内容の所有者](./elaborator.md#source-theorem-formula-payloads) を参照。
`source_algorithm_formula_payloads` は [algorithm formula 内容の所有者](./elaborator.md#source-algorithm-formula-payloads) を参照。
`source_algorithm_core_semantic_payload` は [algorithm Core 全体内容の所有者](./elaborator.md#source-algorithm-core-semantic-payload) を参照。

top-level public API group:

- Context preparation: `CoreContextResult`, `CoreContextError`,
  `CheckerOwnedProvenance`, `CoreItemSeed`, `CoreDependencySummary`,
  `CoreVariableSeed`, `CoreBinderSeed`, `GeneratedOriginSeed`,
  `DefinitionBoundaryKind`, `DefinitionBoundaryStatus`,
  `DefinitionBoundary`, `DefinitionBoundaryRegistry`,
  `GeneratedOriginRegistry`, `CoreItemRegistry`,
  `CoreDependencyResolution`, `BinderSourceRecord`,
  `BinderSourceRegistry`, `ResolvedTypedAstSummary`, `CheckerSiteSummary`,
  `CheckerSiteKind`, `CheckerSiteSeverity`, `CoreContextInput`,
  `CoreContext`, `ElaborationWorklist`, `ElaborationWorkItem`,
  `ElaborationWorkItemKind`, `ElaborationWorkStatus`,
  `prepare_core_context`、`SourceNestedFraenkelCaptureCoreVariable`、
  `SourceNestedFraenkelCaptureCoreVariableTable`、
  `SourceNestedFraenkelCaptureCoreContextHandoff`、
  `SourceNestedFraenkelCaptureCoreContextError`、
  `SourceNestedFraenkelCaptureCoreContextProducer`、
  `SourceBindingCoreVariable`、`SourceBindingCoreVariableTable`、
  `SourceBindingCoreContextHandoff`、`SourceBindingCoreContextError`、
  `SourceBindingCoreContextProducer`、`SourcePredicateCoreItemAssociation`、
  `SourcePredicateCoreItemAssociationTable`、
  `SourcePredicateCoreContextHandoff`、
  `SourcePredicateCoreContextError`、`SourcePredicateCoreContextProducer`、
  `SourceFunctorCoreItemAssociation`、
  `SourceFunctorCoreItemAssociationTable`、
  `SourceFunctorCoreContextHandoff`、`SourceFunctorCoreContextError`、
  `SourceFunctorCoreContextProducer`、
  `SourceAttributeCoreItemAssociation`、
  `SourceAttributeCoreItemAssociationTable`、
  `SourceAttributeCoreContextHandoff`、`SourceAttributeCoreContextError`、
  `SourceAttributeCoreContextProducer`、`SourceModeCoreItemAssociation`、
  `SourceModeCoreItemAssociationTable`、`SourceModeCoreContextHandoff`、
  `SourceModeCoreContextError`、`SourceModeCoreContextProducer`、
  `SourceStructureCoreItemAssociation`、
  `SourceStructureCoreItemAssociationTable`、
  `SourceStructureCoreContextHandoff`、`SourceStructureCoreContextError`、
  `SourceStructureCoreContextProducer`、`SourceStructureCoreNormalizer`、
  `SourceStructureCoreReceipt`、`SourceStructureCoreNormalizationError`、
  `SourcePropertyCarrierCoreContextHandoff`、
  `SourcePropertyCarrierCoreContextError`、
  `SourcePropertyCarrierCoreContextProducer`、
  `SourcePropertyDomainTypeAssociation`、
  `SourcePropertySelectorTypeAssociation`、
  `SourcePropertySelectorTypeContextHandoff`、
  `SourcePropertySelectorTypeContextError`、
  `SourcePropertySelectorTypeContextProducer`、
  `SourcePropertyParameterCoreVariableAssociation`、
  `SourcePropertyParameterCoreContextHandoff`、
  `SourcePropertyParameterCoreContextError`、
  `SourcePropertyParameterCoreContextProducer`、
  `SourcePropertyEqualsSelectorTermSeedAssociation`、
  `SourcePropertyEqualsSelectorTermSeedHandoff`、
  `SourcePropertyEqualsSelectorTermSeedError`、
  `SourcePropertyEqualsSelectorTermSeedProducer`、
  `SourcePropertyEqualsSelectorTermLoweringAssociation`、
  `SourcePropertyEqualsSelectorTermLoweringHandoff`、
  `SourcePropertyEqualsSelectorTermLoweringError`、
  `SourcePropertyEqualsSelectorTermLoweringProducer`
- Type and fact lowering: `TypeAndFactResult`, `TypeAndFactLoweringError`,
  `TypeAndFactLoweringInput`, `TypePredicateSeed`,
  `DeclaredBinderTypeSeed`, `AttributeChainSeed`, `ModeExpansionSeed`,
  `ClusterFactSeed`, `ViewExplanationKind`, `ViewExplanationSeed`,
  `ReductViewSeed`, `ReconsideringSeed`, `ObligationFormulaSeed`,
  `TemplateTypeParameterInhabitationSeed`, `TemplateTypeActualGateSeed`,
  `TemplateSethoodEvidenceKey`, `TemplateTypeParameterSethoodSource`,
  `TemplateTypeParameterSethoodStatus`, `TemplateTypeParameterSethoodSeed`,
  `TemplateSchemeParameterKind`, `TemplateSchemeActualKind`,
  `TemplateSchemeActualStatus`, `TemplateWideningEvidenceStatus`,
  `TemplateWideningEvidenceSeed`, `TemplateSubstitutionCompositionSeed`,
  `TemplateSchemeActualSeed`,
  `CarriedInitialObligationSeed`, `MissingEvidenceKind`,
  `MissingEvidenceSeed`, `TypeAndFactLoweringOutput`,
  `LoweredBinderGuard`, `LoweredModeExpansion`, `LoweredClusterFact`,
  `LoweredTemplateTypeParameterInhabitation`, `TemplateTypeActualGate`,
  `TemplateTypeParameterSethood`,
  `TemplateDirectionalWideningEvidence`, `TemplateSubstitutionComposition`,
  `TemplateSchemeActual`,
  `ViewExplanation`, `ReductView`, `ReconsideredBinding`, `MissingEvidenceRecord`,
  `lower_type_and_fact_inputs`
- Term/formula lowering: `TermAndFormulaResult`,
  `TermAndFormulaLoweringError`, `CoreTermSeedId`, `CoreFormulaSeedId`,
  `TermAndFormulaLoweringInput`, `CoreTermSeed`, `CoreTermSeedKind`,
  `CoreFormulaSeed`, `CoreFormulaSeedKind`, `QuantifierBinderSeed`,
  `FailedSemanticSiteSeed`, `CoreObligationSeed`,
  `TemplateFraenkelSethoodEvidenceSeed`, `TemplateSethoodRecordErrorKind`,
  `FraenkelMembershipObligationSeed`,
  `AlreadyCarriedFraenkelMembershipSeed`,
  `TermAndFormulaLoweringOutput`, `GeneratedOriginUse`,
  `GeneratedOriginReuseSource`, `LoweredGeneratedObligation`,
  `AlreadyCarriedGeneratedObligation`, `lower_term_and_formula_inputs`
- Definition/proof/algorithm lowering: `DefinitionLoweringResult`,
  `DefinitionLoweringError`, `DefinitionLoweringInput`, `DefinitionSeed`,
  `DefinitionBodySeed`, `GuardedDefinitionBranchSeed`,
  `DefinitionGuardSeed`, `DefinitionCorrectnessSeed`,
  `DefinitionObligationSeed`, `DefinitionLoweringOutput`,
  `DefinitionItemStatusUpdate`, `DefinitionCorrectnessRecord`,
  `DefinitionGeneratedDependencyRecord`, `OtherwiseGuardRecord`,
  `lower_definition_inputs`, `ProofLoweringResult`, `ProofLoweringError`,
  `ProofLoweringInput`, `ProofSeed`, `ProofSkeletonSeed`, `ProofNodeSeed`,
  `ProofFormulaRef`, `ProofJustificationSeed`, `ProofTerminalGoalSeed`,
  `MalformedProofSkeletonSeed`, `ProofLoweringOutput`,
  `ProofStatusRecord`, `ProofTerminalObligationRecord`,
  `ProofTerminalCitationRecord`, `lower_proof_inputs`,
  `ExactTask180LoweringError`, `lower_exact_task180_handoff`,
  `AlgorithmLoweringResult`, `AlgorithmLoweringError`,
  `AlgorithmLoweringInput`, `AlgorithmSeed`, `AlgorithmPayloadSeed`,
  `AlgorithmStmtSeed`, `AlgorithmMatchArmSeed`,
  `AlgorithmLoweringOutput`, `lower_algorithm_inputs`
- source theorem-skeleton lowering: `lower_source_theorem_skeletons`, `lower_source_theorem_skeletons_with_types`（[仕様の所有元](./elaborator.md)）。
- `source_theorem_core_semantic_payload`: [限定した Core 内容の所有元](./elaborator.md#source-theorem-core-semantic-payload)。
- `SourcePredicateCoreContextProducer::lower`: [最初の文脈ベースライン](elaborator.md#first-source-context-baseline)。

対応:

| Spec promise | Source evidence | Test evidence | Status |
|---|---|---|---|
| Step 1 は explicit checker/resolver/session payload 上で deterministic core context を準備し、raw syntax を scan しない。 | context seed/input/output type、registry、summary、worklist、`prepare_core_context`、lint boundary guard。 | task 8 の `src/elaborator.rs` test、`core_source_stays_off_frontend_and_downstream_boundaries`。 | explicit checker-owned payload summary について実装済み。 |
| Core Task 33C4C8はimmutable Task33C capabilityをconsumeし、whole owner `SymbolId`をexisting valid functor itemへjoinし、captured `x,y`だけをauthenticated private capture orderのfresh free term Core variableとしてinstallする。 | `src/elaborator.rs`の`SourceNestedFraenkelCaptureCoreVariable`、table、`SourceNestedFraenkelCaptureCoreContextHandoff`、typed error、producer、private complete validation。 | `mizar-test`のprivate real-C4C7 test、Core helper/error test、public enum/boundary lint。 | Zero-semantic standalone associationとして実装。`CoreContextInput`/Typed/Resolved slot、Core35 semantics、parameter/argument、generated origin、active routeなし。 |
| Step 2 は soft type/fact data を explicit predicate、assumption、view provenance、任意の reduct-view metadata、template type-parameter inhabitation assumption、template type-actual gate record、template type-parameter sethood record、scheme-actual validation record、carried obligation、diagnostic、deferred seed へ lower し、registration activation はしない。 | type/fact seed/output type、`TemplateTypeParameterInhabitationSeed`、`TemplateTypeActualGateSeed`、`TemplateTypeParameterSethoodSeed`、`TemplateTypeParameterSethood`、`TemplateSchemeActualSeed`、`TemplateSchemeActual`、`lower_type_and_fact_inputs`。 | declared binder、attribute、mode、cluster fact、`qua`、reconsidering、carried/missing evidence の task 9 test。task 27 は空の reduct-view metadata を reject する。task 28 は schema inhabitation assumption、accepted actual-gate evidence preservation、missing-existential diagnostic、invalid gate payload rejection を test する。task 29 は directional scheme-actual evidence、skipped guard seed、predicate/functor/algorithm actual form、enclosing-parameter substitution metadata、diagnostic-only rejection、malformed payload の fail-closed を test する。task 30 は bound/constraint sethood record、bare missing row、malformed/duplicate sethood row を test する。 | explicit checker-owned payload について実装済み。Step 2 は view term、reject された template type actual に対する actual-side existential axiom、instantiated functor guard axiom、active guard VC、新しい scheme symbol、source-derived closure expansion、または bare template type parameter の sethood を作らない。 |
| Step 3 は term/formula、inserted/source `qua`、stable choice、Fraenkel comprehension、failed site、generated origin、generated obligation を lower する。checker-owned reduct payload を持つ `qua` は順序付き `Apply` view term へ lower し、no-reduct view は base term を再利用する。template-parameter Fraenkel sethood evidence は accepted Step 2 sethood record を cross-reference しなければならない。 | term/formula seed/output type、`ReductViewSeed`、`ReductView`、`TemplateFraenkelSethoodEvidenceSeed`、`lower_term_and_formula_inputs`。 | surface form、generated origin reuse/delta、sethood evidence、failed error node、quantifier guard の task 10 test。task 27 は renamed-edge、composed/multi-path、exact-instance guard、空の reduct-view payload case を test する。task 30 は accepted bound/constraint sethood reference、bare-parameter missing-sethood rejection、通常の non-template Fraenkel evidence、malformed cross-reference failure を test する。 | explicit seed と checker-owned reduct-view/sethood payload について実装済み。source-derived view/sethood payload extraction は external。 |
| Step 4 は definition expansion boundary を explicit に保ち、correctness obligation と generated dependency を記録する。 | definition seed/output type と `lower_definition_inputs`。 | boundary、correctness seed、generated dependency、skipped/error status の task 11 test。 | 実装済み。 |
| Step 5 は proof skeleton、thesis tracking、label、citation、malformed root、terminal obligation seed を lower し、proof acceptance はしない。 | proof seed/output type と `lower_proof_inputs`。 | proof form、citation、terminal goal、label、malformed/error case、durable terminal citation の task 12 test。 | 実装済み。 |
| Core Task 31 は authenticated public/exported metadata だけを使い、proof acceptance を行わず、exact checker Task-180 singleton handoff を1つの deterministic `CoreIr` へ atomic に project する。 | `ExactTask180LoweringError`、`lower_exact_task180_handoff`、exact preflight/draft/provenance/postvalidation helper、および `src/elaborator.rs` の `ExportStatus`/`Visibility` のみに限定した resolver-boundary lint exception。 | Task-31 exact adapter unit test、existing contradiction fixture、その committed `type_elaboration` CoreIr snapshot。 | exact Task-180 bundle のみ実装済み。broader source-to-core extraction は deferred のまま。 |
| Step 6 は contract、ghost/runtime metadata、local `Pick` binder、source/provenance preservation、diagnostic を持つ algorithm shell を lower し、CFG construction はしない。 | algorithm seed/output type と `lower_algorithm_inputs`。 | shell form、malformed statement、source/provenance、status、diagnostic aggregation の task 13 test。 | 実装済み。 |
| Public enum は downstream forward-compatible。 | `src/elaborator.rs` の public enum 上の `#[non_exhaustive]`。 | `public_core_enums_are_forward_compatible_and_documented`。 | task 21 で guard 済み。 |

### `control_flow`

Source: `crates/mizar-core/src/control_flow.rs`。owning spec:
`control_flow.md`。

生成される public dense id:

- `ControlFlowId`, `BasicBlockId`, `LocalId`, `LoopId`,
  `ControlFlowExitId`, `ProgramContextId`, `ContextFactId`,
  `AssignmentEffectId`, `CallSiteId`, `ControlFlowDiagnosticId`,
  `ObligationHandoffId`

生成される public table:

- `ControlFlowTable`, `ControlFlowBlockTable`, `ControlFlowLocalTable`,
  `ProgramContextTable`, `ContextFactTable`, `AssignmentEffectTable`,
  `CallSiteTable`, `ControlFlowLoopTable`, `ControlFlowExitTable`,
  `ControlFlowDiagnosticTable`, `ObligationHandoffTable`

literal top-level public item:

- `ControlFlowOutput`, `ObligationSeedHandoff`, `ObligationHandoffEntry`,
  `ObligationHandoffOrigin`, `ControlFlowObligationSite`,
  `ControlFlowObligationSiteKind`, `ControlFlowIr`, `ControlFlowBlock`,
  `ControlFlowTerminator`, `ControlFlowSwitchArm`, `Reachability`,
  `ControlFlowLocal`, `LocalKind`, `LocalDeclaration`, `LocalMutability`,
  `ProgramContext`, `ContextFact`, `ContextFactKind`, `AssignmentEffect`,
  `AssignmentEffectTarget`, `CallSite`, `ControlFlowContractSet`,
  `ContractSite`, `ContractSiteKind`, `ContractSitePlacement`,
  `AssertionSite`, `AssertionPlacement`, `LoopInvariantSite`,
  `LoopInvariantPlacement`, `TerminationMeasureSite`,
  `TerminationMeasurePlacement`, `ControlFlowLoop`, `ControlFlowExit`,
  `ControlFlowExitKind`, `ControlFlowGhostTable`, `GhostVisibility`,
  `ControlFlowTerminationPlan`, `TerminationSite`, `TerminationSiteKind`,
  `ControlFlowSourceMap`, `ControlFlowStatementPlacement`,
  `ControlFlowDiagnostic`, `ControlFlowDiagnosticKind`,
  `build_control_flow_ir`, `build_obligation_seed_handoff`

対応:

| Spec promise | Source evidence | Test evidence | Status |
|---|---|---|---|
| Phase-10 CFG construction は core algorithm shell から deterministic block、edge、local、context、statement placement、source map、structural diagnostic、debug rendering を作る。 | generated id/table、`ControlFlowOutput`, `ControlFlowIr`, block/local/context/source-map/diagnostic shape、`build_control_flow_ir`, `debug_text`。 | task 15 の `src/control_flow.rs` test、determinism integration suite。 | explicit core fixture について実装済み。 |
| contract、assertion、invariant、ghost-effect、termination、context-fact attachment は source-mapped で、VC は生成しない。 | `ControlFlowContractSet`, `ContractSite`, `AssertionSite`, `LoopInvariantSite`, `TerminationMeasureSite`, `ControlFlowGhostTable`, `ControlFlowTerminationPlan`, context fact/effect。 | placement、ghost isolation、context fact、decreasing site の task 16 test。 | 実装済み。 |
| Flow diagnostic は use-before-assignment と unreachable statement を stable ordering と local structured class のみで cover する。 | `ControlFlowDiagnostic`, `ControlFlowDiagnosticKind`, diagnostic source-map row、builder code の stable sorting/remapping。 | task 17 diagnostic test。 | 実装済み。public diagnostic code-space は external。 |
| Obligation handoff は existing core seed を clone し、flow-derived deferred seed を emit するが、`VcId` 割り当てや `ObligationAnchor` 構築はしない。 | `ObligationSeedHandoff`, `ObligationHandoffEntry`, `ObligationHandoffOrigin`, `ControlFlowObligationSite`, `build_obligation_seed_handoff`。 | exact source/provenance/site/order と deferred flow seed の task 18 test、determinism suite。 | seed のみとして実装済み。VC/proof/kernel schema は external。 |
| Public enum は downstream forward-compatible。 | `src/control_flow.rs` の public enum 上の `#[non_exhaustive]`。 | `public_core_enums_are_forward_compatible_and_documented`。 | task 21 で guard 済み。 |

### `source_sequent`

Source: `crates/mizar-core/src/source_sequent.rs`. Spec: [source_sequent.md](./source_sequent.md).
public item: `DefinitionExpr`, `DefinitionItem`, `DefinitionRole`, `DefinitionSequence`, `SourceSequentCheck` (検査済み結果の再 export), `lower_source_sequent`.

## Cross-Cutting Test And Guard Evidence

| Evidence | Coverage | Status |
|---|---|---|
| `src/core_ir.rs`, `src/binder_normalization.rs`, `src/elaborator.rs`, `src/control_flow.rs` の module-local unit test。 | Data validation、substitution/canonicalization、explicit-payload lowering、CFG construction、diagnostic、handoff、deterministic rendering。 | Active Rust coverage。 |
| `crates/mizar-core/tests/determinism_suite.rs`。 | fresh public-API fixture rebuild、structural equality、byte-stable rendering、binder canonicalization、CFG と handoff ordering。 | task 20 の active Rust coverage。 |
| `crates/mizar-core/tests/lint_policy.rs`。 | workspace/crate boundary、public module/spec pairing、frontend/downstream boundary、public enum policy、source/spec audit coverage。 | Active guard coverage。 |
| `tests/coverage/spec_trace.toml`。 | exact Task-180 `type_elaboration` CoreIr snapshotと、broader source-derived `type_elaboration` / `proof_verification` seamのdeferred記録。 | Core Task-31 covered rowとtask-19 broad deferred row。 |

## Core-33 standalone source local-binder mapping

Canonical [CORE-SOURCE-LOCAL-BINDER-CONTEXT-33LB contract](../../task_contracts/ja/CORE-SOURCE-LOCAL-BINDER-CONTEXT-33LB.md)は
`src/elaborator.rs`へ`SourceBindingCoreVariable`、immutable ordered table、
`SourceBindingCoreContextHandoff`、non-exhaustive error、
`SourceBindingCoreContextProducer`を追加する。Producerはcomplete checker `BindingEnv`
1個をconsumeし、normal reserve/defaultおよびresolver-local definition-parameter rowだけを
validateし、complete checked used-ID inventoryより上へfresh Core variableをallocateして、
postvalidation後だけexact `BindingId` associationを公開する。

Core unit test 4件がdeterministic metadata/provenance、populated max-plus-one allocation、
private malformed-association rejection、environment/unsupported/overflow rejectionをcoverする。
Existing private mizar-test consumerはreserve-only readinessとexact Task-248 Profile-A
reserve/local-shadow handoffをcoverする。これはactive Rust/private real-source boundary
evidenceだけで、Core item、`CoreIr`、snapshot、trace credit、active route、Task277B readinessを
作らない。General Core 33と`MT10-CIR-TE`は`CORE-AUDIT-G001`/`G002`に残る。

## Core-33 Task259 predicate item context mapping

Canonical [CORE-SOURCE-PREDICATE-ITEM-CONTEXT-33I259 contract](../../task_contracts/ja/CORE-SOURCE-PREDICATE-ITEM-CONTEXT-33I259.md)が
first nonempty source-item/Core-item associationを所有する。Public Core surfaceは
`src/elaborator.rs`のimmutable association row/table、standalone handoff、non-exhaustive
error、producerである。Exact real Task259 private consumerがpredicate definition contextから
Task248 context linkを通るsource item 1件へのidentity chainと、whole predicate `SymbolId`から
valid public Core predicate item 1件へのjoinを証明する。

これはzero corpus/trace creditのRust/private real-source boundary evidenceである。Handoffを
serializeせず、general multi-definition Core-33 inventoryをcloseしない。
`CORE-AUDIT-G001`/`G002`はそのfollow-upとfirst complete `MT10-CIR-TE` snapshotをretainする。

## Core-33 Task260 functor item context mapping

完了した [CORE-SOURCE-FUNCTOR-ITEM-CONTEXT-33I260 contract](../../task_contracts/ja/CORE-SOURCE-FUNCTOR-ITEM-CONTEXT-33I260.md) が、Task260固有二行 Core mapping、identity/provenance と default-deny invariant、review、verification の詳細 evidence を所有する。Implementation/verification/exact task-only commit `f8e9fc21` は complete。これは zero semantic/execution/coverage credit の private-probe-only mapping であり、specification、test intent、trace、coverage state は不変である。

## Core-33 Task261 attribute item context mapping

Freeze済みの [CORE-SOURCE-ATTRIBUTE-ITEM-CONTEXT-33I261 contract](../../task_contracts/ja/CORE-SOURCE-ATTRIBUTE-ITEM-CONTEXT-33I261.md) は、canonical ordinary attribute-definition/source-context identityをvalid public Core `Attribute` item 1件とtyped・source-ordered `SourceAttributeDefinitionId` association row 1件へmapする。Exact context linkとwhole symbol identityがjoinであり、source order、inner range、provenanceはvalidation boundaryである。Implementation/verification/exact task-only commit `4c6ecafc2a9bee7a4eb6e3f27336733fc672bd57` はcomplete。このmappingはzero semantic/execution/coverage credit・private-probe-only。Specification、test intent、trace status/backlink、coverage stateは変更しない。Core34--36、`GeneratedOrigin`、production/`MT10-CIR-TE` install、generic API/slot/installer、Task277Bはdeferred/not-readyのままとする。

## Core-33 Task262 mode item context mapping

Freeze済みの [CORE-SOURCE-MODE-ITEM-CONTEXT-33I262 contract](../../task_contracts/ja/CORE-SOURCE-MODE-ITEM-CONTEXT-33I262.md) は、canonical ordinary mode-definition/source-context identityをvalid public Core `Mode` item 1件とtyped・source-ordered `SourceModeDefinitionId` association row 1件へmapする。Exact context linkとwhole symbol identityがjoinであり、source order、inner range、provenanceはvalidation boundaryである。Implementation/verification complete、documentation repair後final review no findings。このmappingはzero semantic/execution/coverage credit・private-probe-only。Specification、test intent、trace status/backlink、coverage stateは変更しない。Core34--36、`GeneratedOrigin`、production/`MT10-CIR-TE` install、generic API/slot/installer、Task277Bはdeferred/not-readyのままとする。

## Core-34 Task264 selector/type context mapping

Frozen [Task34I264 contract](../../task_contracts/ja/CORE-SOURCE-PROPERTY-SELECTOR-TYPE-CONTEXT-34I264.md)
はauthenticated Task264 `marker` targetとexplicit return member row 1/root 2の
zero-credit associationを所有する。Complete Task33I264 carrier contextとcomplete
source-type handoffを別々にconsumeし、共通environmentとexact typed profileをvalidateし、
両inputをby-value retainする。Debug textはreplay evidenceでありrow reconstruction source
ではない。Complete profileはmember row 0も含むが、lower authenticated edgeなしに
field→row 0 associationをclaimしない。

Representation-only sliceで、normalized Core type、selector item、`CoreDefinition` row/body、
term/formula/fact/obligation/production route/trace/coverage creditを追加しない。IR264が
authenticated owner valueを供給済みで、Core35/36 semantic inputはseparate。Task277Bは
not-ready。

## CoreIR IR264 Structure-Property Definition Owner Mapping

Frozen [IR264 contract](../../task_contracts/ja/CORE-STRUCTURE-PROPERTY-DEFINITION-OWNER-IR264.md)
はitem-only `CoreDefinition` ownershipをprivate-field `CoreDefinitionOwner`へ置換する。
Ordinary item ownership/Step4 item-keyed mapは不変。Property formは`core_ir.rs`内の
Task34I264 handoff inherent methodだけがmintし、exact source/module、carrier structure item、
authenticated `marker` symbolをretainする。

CoreIR validationはbodyより前にinvalid/missing anchor、non-valid/non-structure anchor、symbol
mismatch、foreign source/module、carrier aliasをrejectする。Rust testはfull matrix、legacy item
debug bytes、Task264 means/equals owner output、mechanical VC fixture compatibilityをcoverする。
Derived `design_drift`/`test_gap`だけを閉じ、property item、definition row/body、source-derived
semantics、trace/coverage creditを追加せず、Core35/36はdeferredのまま。

## Core-34D264 Task264 domain/return type input mapping

Completed [Task34D264 contract](../../task_contracts/ja/CORE-SOURCE-PROPERTY-DOMAIN-RETURN-TYPE-34D264.md)
はcomplete Task34I264 capabilityへmissing durable domain sideを追加する。Checker
parameter binding 0からwritten-type application 0/root 0を辿り、property target 0が
same subjectを使うことを証明し、exact whole `Task264Carrier` symbolをretained Core
carrier itemへjoinする。Existing `marker` return associationはmember/root `1/2`のまま。

Bounded Core34 `design_drift`/`source_drift`/derived Rust `test_gap`だけを閉じる。
Normalized type/guardは作らず、protected test intent、trace status、snapshot、semantic
coverage、production routeは不変。Core35がlater term/formula body inputをownし、
Core36 definition/correctness/coherenceはdeferred。

## Core-33P264 Task264 parameter Core context mapping

Implemented [Task33P264 contract](../../task_contracts/ja/CORE-SOURCE-PROPERTY-PARAMETER-CONTEXT-33P264.md)
はexisting Task264 definition parameter `M`をexisting Task33LB free-term Core-variable
representationへmapする。Complete checker source context、property parameter/domain row、
carrier Core context、deterministic 33LB outputがassociation
`parameter/binding/core-var=0/0/0`をauthenticateする。

Implemented family/test 2件がbounded `source_drift`/`test_gap`/`design_drift`をcloseする。
`spec_gap`、protected test-intent/trace/metadata change、semantic credit、
production routeなし。Core35 body lowering/Core36はdeferred。

## Core-35E264 Task264 equals selector seed input

Implemented [Task35E264 contract](../../task_contracts/ja/CORE-SOURCE-PROPERTY-EQUALS-SELECTOR-SEEDS-35E264.md)
はcompleted Task33P264/Task264Dをauthenticated IR264 property ownerとjoinする。Sourceは
`Var(M)`/`Select(carrier, seed0)`のlocal `CoreTermSeed` 2件だけをpublishし、
lowered term id/table/source mapは作らず、property bodyをcarrier item 0へattributeしない。

Implemented handoff/private assertion 2件がbounded `design_drift`/`source_drift`/
`test_gap`をcloseする。`spec_gap`/protected test-intent/trace/metadata changeなし。
Owner-aware Core35 lowering、means `it`、Core36、production route、coverage creditはdeferred。

## Core-35L264 Task264 equals selector term lowering

Implemented [Task35L264 contract](../../task_contracts/ja/CORE-SOURCE-PROPERTY-EQUALS-SELECTOR-LOWERING-35L264.md)
はcomplete Task35E264 handoff向けspecialized pure-term consumerを選ぶ。Exactly `Var(M)`と
`Select(carrier, term0)`をunattached two-row `CoreTermTable`へlowerし、merged sourceを
term-only `CoreSourceMap`へrepeatし、authenticated non-item property ownerをdelegateする。

Specialized lowerer/private assertion 2件がbounded `design_drift`/`source_drift`/
`test_gap`をcloseする。`spec_gap`なし。Generic lowerer、
`CoreIr`、definition/body state、active route、protected artifact、trace/metadata、behavior、
coverage creditは不変。

## Source-Undocumented Behavior Pass

この audit は、source behavior を module spec、active Rust test、lint guard、
traceability row、または明示 gap classification に対応づけるまで inventory として
扱う。現在の top-level public item はすべて上の module inventory に分類され、
correspondence row で promised behavior と spec/test evidence に結びつけられている。

現在の public surface に `source_undocumented_behavior` は残っていない。active な
source-derived `.miz` / snapshot test でまだ cover できない item は undocumented
source behavior ではなく、下の follow-up register で分類した unavailable seam である。

## Remaining Gaps

| ID | Class | Evidence | Owner | Unblock condition | Target follow-up / downstream phase |
|---|---|---|---|---|---|
| CORE-AUDIT-G001 | `external_dependency_gap` | source-to-checker extraction が full source-derived `ResolvedTypedAst` payload、`qua` の real view-path / reduct-functor payload、production source-to-core fixture をまだ block している。 | Tasks 266-268/Core Task 31はexact Task-180 slice、checker Tasks 248-264/269-279とCore Tasks 33-47は残る全bounded checker-to-Core familyを所有する。 | `mizar-core` が raw syntax を再 scan せずに checker-ready payload を利用できる。 | `source_family_decomposition.md`のdependency-ready descendantだけをprepared consumer付きで実装する。 |
| CORE-AUDIT-G002 | `external_dependency_gap` | Core Task 31はTask-180 `CoreIr`向けexact source-derived `type_elaboration` snapshotを1件提供した。non-Task-180 `CoreIr`全family、全`ControlFlowIr`、`proof_verification` snapshot runnerは未提供。 | Core Tasks 33-53と`MT10-CIR-TE`/`FS`/`AS`/`ALG`/`MT10-CFG-PV`がremaining family/consumerを所有する。 | stage runnerが残るreal checker payload由来`CoreIr`/`ControlFlowIr` baselineを比較できる。 | bounded descendant実装にattachedしたsnapshotだけactive化し、Task-31 shortcutやempty snapshot infrastructureをgeneralizeしない。 |
| CORE-AUDIT-G003 | `external_dependency_gap` | artifact schema emission、proof acceptance、VC generation、kernel checking は downstream または cross-crate work。 | `mizar-artifact`, `mizar-proof`, `mizar-vc`, `mizar-kernel` phase。 | downstream crate が core/control-flow handoff の accepted schema と consumer を定義する。 | `mizar-core` を proof acceptance / kernel checking に変えず consumer を接続する。 |
| CORE-AUDIT-G004 | `external_dependency_gap` | concrete `VcId`、`ObligationAnchor`、VC fingerprint、proof/cache reuse anchor、downstream artifact identity は `mizar-core` の責務外。 | VC Tasks 30-31がfirst exact contract/slice、Task-30 descendantが残るsource-derived VC familyを所有する。artifact reuseはdownstream deferred。 | downstream identity と anchor contract が存在する。 | accepted core obligation seed/local pathだけをdownstream anchorへmapする。 |
| CORE-AUDIT-G005 | `external_dependency_gap` | source-derived call/result request metadata、pattern、snapshot、claim、rich algorithm payload seamはsyntax-free checker projectionを必要とし、concrete call/result substitutionはVC-owned。 | Core Tasks 42-47がjoint source/checker/Core route、Core Tasks 48-53がCFG route、VC Task-30 decompositionがsubstitution/VC descendantを所有する。 | source form向けexplicit projectionとbounded consumerが存在する。 | Named descendantだけを実装し、Core/CFGはsubstitution requestを搬送するが生成/適用しない。 |
| CORE-AUDIT-G006 | `deferred` | Public diagnostic code-space はこの crate が割り当てない。 | Diagnostics registry owner。 | shared public diagnostic registry と allocation policy が存在する。 | current local structured class を保ったまま public code を割り当てる。 |

original auditでは新しい`mizar-core` implementation taskを開かなかった。Task 265は
そのgeneric ownershipを後からsupersedeし、完了Task 31がexact Task-180 slice、
完了docs-only Task 32が`source_family_decomposition.md`でCore Tasks 33-53と
prepared consumer 5個を割り当てた。Gates A1/S1、artifact schema、public code、
concrete call/result substitution、coverage/status changeはnamed ownerに残る。
diagnosticsとSteps 6/7 proof/kernel/artifact workはdeferred。完了VC Task 30はdocs-only
VC 31-55 ownership decompositionを提供し、VC Task 31が次のsequential STEP 5
implementationとしてexact Core Task-31 mappingだけを受け取る。decomposition自体は
VC generation/acceptance creditを与えない。

Task 267 accepted-contract historyは
`PendingAutomaticProof` -> `False` -> direct `TerminalGoal` -> `proof/0`の
Active `TheoremProof` 1件に確定し、table cardinality/identity/source/versioned
provenance key/source map/atomic pre-postvalidationを固定した。statusとnarrow
mappingを固定した。Task-268 checker tableとTask-31 narrow
`lower_exact_task180_handoff` adapterはこのmappingをexact source/committed
snapshotについて実装済みである。`Valid`/public item metadataはstructural/name
visibilityだけで、pending/Active statusはverified-premise、acceptance、discharge、
accepted-artifact publicationを禁止する。VC、non-Task-180 Core/CFG全family、
Steps 6/7はowning taskまでdeferred。

## Task 33I263 source/specification boundary

Canonical [Task 33I263 contract](../../task_contracts/ja/CORE-SOURCE-STRUCTURE-ITEM-CONTEXT-33I263.md)
はexisting Chapter5 Task263 transportをstructural Core item shell 2件へmapする。
Exact checker definition identityがwhole-symbol Core itemを選び、authenticated
child1/parent0 inheritanceがDerived→Base local dependencyを選ぶ。`Valid`はitem
shape/visibilityだけをauthenticateする。

Bounded Core association `design_drift`とprivate `test_gap`だけを閉じ、spec、test
intent、trace status、expectation、coverageは変更しない。Constructor/member/view/
coherence semantics、Core34--36、production install、`MT10-CIR-TE`はopenのまま。

## Task 33I264 source/specification boundary

Canonical [Task 33I264 contract](../../task_contracts/ja/CORE-SOURCE-PROPERTY-CARRIER-ITEM-CONTEXT-33I264.md)
はchecker-authenticated same-source `Task264Carrier` identityだけをexisting public valid
Core `Structure` item 1件へmapする。Exact whole `SymbolId` lookupだけがjoinで、
definition/contribution/origin、target/property link、Core source/provenance/boundary/worklist
shapeはvalidation evidenceである。

Bounded carrier-association `design_drift`/private `test_gap`をzero semantic/coverage creditで
閉じる。Property-implementation shell/field/propertyにCore itemは割り当てない。
Selector/type ownerはCore34、definition body/correctnessはapplicable Core35後のCore36。
Spec、test intent、trace status、expectation、diagnostic、acceptanceは不変。
