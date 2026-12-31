//! Follow a requirement or sidecar in a user-supplied tests root. See examples/spec-trace.
use std::env;
use std::error::Error;
use std::path::Path;

use mizar_test::{
    DiscoveryConfig, SpecRequirementId, TestProfile, ValidationMode, build_test_plan,
};

fn main() -> Result<(), Box<dyn Error>> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let [root, selector, key] = args.as_slice() else {
        return Err("usage: spec-trace TESTS_ROOT (--spec ID | --expect WORKSPACE_PATH)".into());
    };
    if root.is_empty() || !matches!(selector.as_str(), "--spec" | "--expect") || key.is_empty() {
        return Err("select an exact --spec ID or --expect WORKSPACE_PATH".into());
    }
    let workspace = env::current_dir()?;
    let manifest_path = Path::new(root).join("coverage/spec_trace.toml");
    let plan = build_test_plan(&DiscoveryConfig {
        workspace_root: workspace.clone(),
        tests_root: root.into(),
        manifest_path: manifest_path.clone(),
        profile: TestProfile::Full,
        validation_mode: ValidationMode::Metadata,
    })?;
    for diagnostic in &plan.diagnostics {
        eprintln!("{diagnostic}");
    }
    if plan.error_count() != 0 {
        return Err("invalid test plan".into());
    }

    let normalized = mizar_test::path_rules::absolute_from(&workspace, &manifest_path);
    let manifest_path = if manifest_path.is_absolute() {
        normalized.as_path()
    } else {
        normalized.strip_prefix(&workspace).unwrap_or(&normalized)
    };
    let (refs, cases) = if selector == "--expect" {
        let case = plan
            .cases
            .iter()
            .find(|case| {
                case.expectation_path
                    .strip_prefix(&workspace)
                    .is_ok_and(|path| path.as_os_str() == key.as_str())
            })
            .ok_or_else(|| format!("unknown expectation {key:?}"))?;
        (
            case.expectation.spec_refs.clone(),
            std::slice::from_ref(case),
        )
    } else {
        (vec![SpecRequirementId(key.clone())], plan.cases.as_slice())
    };
    let requirements = plan.manifest.by_id();
    for id in refs {
        let requirement = requirements
            .get(&id)
            .ok_or_else(|| format!("unknown spec ref {:?}", id.0))?;
        let row = plan
            .coverage_report
            .requirements
            .iter()
            .find(|row| row.id == id)
            .ok_or("missing coverage row")?;
        let missing = row
            .missing_shapes
            .iter()
            .map(|s| s.as_str())
            .collect::<Vec<_>>();
        println!(
            "manifest={manifest_path:?} spec={:?} source={:?} section={:?}",
            row.id.0, requirement.source, requirement.section
        );
        println!(
            "  stage={} required={} shape={} stored={} listed={}",
            row.stage,
            row.required,
            row.coverage.as_str(),
            row.stored_status.as_str(),
            requirement.tests.len()
        );
        let e = &row.evidence;
        println!(
            "  plan metadata (all profiles, no execution) computed={} missing={missing:?}",
            row.computed_status.as_str()
        );
        println!(
            "  evidence pass={} fail={} diagnostic={} snapshot={} property={} manual_review={}",
            e.pass, e.fail, e.diagnostic, e.snapshot, e.property, e.manual_review
        );
        for case in cases {
            let expected = &case.expectation;
            if !expected.spec_refs.contains(&id) {
                continue;
            }
            let path = case.expectation_path.strip_prefix(&workspace)?;
            let link = if requirement.tests.iter().any(|test| test == path) {
                "reciprocal"
            } else {
                "unlisted"
            };
            println!(
                "  {link} case={:?} stage={} kind={} expected={} phase={} profiles={:?}",
                case.id.0,
                expected.stage,
                expected.kind,
                expected.expected_outcome,
                expected.expected_phase.map_or("-", |phase| phase.as_str()),
                expected.profiles
            );
            println!(
                "    source={:?} expectation={path:?}",
                case.source_path.strip_prefix(&workspace)?
            );
        }
    }
    Ok(())
}
