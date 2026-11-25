# Task PERF-E03: Borrowed canonical artifact serialization
Canonical language: English; [Japanese pointer](../ja/PERF-E03.md).
Status: frozen. Tier: full. Owner: [Artifact plan](../../mizar-artifact/en/00.crate_plan.md#responsibility); consumers: existing schema hashers and published artifact readers/writers.
Dependencies: [roadmap PERF-E03](../../performance_optimization_roadmap.md#work-packages), PERF-A01 measurement method and PERF-B01 completed per dispatch. Ready for bounded store optimization.
Authority: [spec23.4](../../../spec/en/23.package_management_and_build_system.md#234-build-lifecycle-and-reproducibility), [spec23.5.1](../../../spec/en/23.package_management_and_build_system.md#2351-mizirjson-artifact-format), [canonical rules](../../mizar-artifact/en/store.md#canonical-utf-8-json), [hash exclusions](../../mizar-artifact/en/store.md#hash-excluded-local-fields), [validating reads](../../mizar-artifact/en/store.md#validating-reads), [manifest scope](../../mizar-artifact/en/manifest.md#scope).

## Scope and decisions

`source_drift`: store hash_input clones a filtered JSON tree, renders a separate canonical string, then copies it into the hash frame. Serialize borrowed nodes with object-key exclusions directly into the existing frame buffer and insert its UTF-8 byte length; preserve the public hash_input string and hash_text construction exactly. Reuse the existing serializer, without a parallel JSON representation or public seam.
Change only store.rs, its existing tests, this paired contract and paired owner-plan pointers. Published bytes, schemas, versions, domains, error precedence, exclusion semantics (absent paths, parent precedence, no array traversal), atomic I/O and manifest publication remain identical. No language/proof/acceptance, spec/.miz/expectation, receipt inventory, full-test policy, ownership or coverage changes; spec_coverage_audit stays untouched.
Internal caches remain with mizar-cache and IR producers: no binary format without measured benefit and owner scope. No dependencies, public types/fields/APIs, new persistent format, producer integration or owner-gated work.

## Test matrix and measurement

Cap: six case families, using existing store fixtures; no new shared genuine fixture required.
1. Scalars, empty containers, integers, controls and Unicode: exact canonical bytes and independent framed text/hash equality, including UTF-8 byte lengths and decimal length boundaries.
2. Nested object exclusions, duplicate/absent/overlapping paths, all fields excluded and scalar/array barriers: exact independently constructed filtered JSON and frame/hash; input remains unchanged.
3. Geometric object/array payloads with empty and nonempty exclusions: unchanged before/after frame/digest; separate build/run time and RSS, repeated optimized runs, evidence outside doc using A01's method and limitations.
4. Existing domain/version tests: unchanged domain separation and version refusal.
5. Existing publication/read/manifest/determinism suites: unchanged canonical bytes, corruption/hash refusal, atomic visibility, path/symlink guards and manifest integrity.
6. Existing short genuine source-to-publication check and proof-verification corpus: unchanged outputs and acceptance.

## Reviews, verification and exit

Independent specification/test-intent review before freeze; test sufficiency, implementation precision, removable-only volume, source/document consistency and final nine-gate quality review. No repeated specification review unless scope changes.
Freeze: both lint_policy suites including paired links/fragments/volume. Implementation: cargo fmt --check; cargo clippy --all-targets --all-features -- -D warnings; cargo test -p mizar-checker --test lint_policy; cargo test -p mizar-test --test lint_policy; cargo test -p mizar-artifact; cargo test -p mizar-build --test determinism_suite; genuine publication check; cargo run -p mizar-test -- proof-verification. Jobs four. Full cargo test only on a named cadence trigger; this no-push lane defers sealed integration to Muse.
Exit: exact compatibility and bounded performance comparison, all reviews and required focused checks pass, freeze then implementation committed as one changed task. Internal representation choice grants no semantic credit.
