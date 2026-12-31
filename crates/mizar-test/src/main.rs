use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use mizar_test::{
    DiscoveryConfig, TestPlan, TestProfile, ValidationMode, build_test_plan,
    run_advanced_semantics_corpus, run_declaration_symbol_corpus, run_formula_statement_corpus,
    run_parse_only_corpus, run_proof_verification_corpus, run_syntax_smoke_corpus,
    run_type_elaboration_corpus,
};

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<ExitCode, String> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let Some(command) = args.first() else {
        return Err(usage());
    };
    if !matches!(
        command.as_str(),
        "plan"
            | "parse-only"
            | "syntax-smoke"
            | "declaration-symbol"
            | "type-elaboration"
            | "formula-statement"
            | "proof-verification"
            | "advanced-semantics"
    ) {
        return Err(usage());
    }

    let mut workspace_root = PathBuf::from(".");
    let mut tests_root = PathBuf::from("tests");
    let mut manifest_path = PathBuf::from("tests/coverage/spec_trace.toml");
    let mut validation_mode = ValidationMode::Metadata;
    let mut trace_inventory = false;
    let mut idx = 1;
    while idx < args.len() {
        match args[idx].as_str() {
            "--trace-inventory" if command == "plan" => trace_inventory = true,
            "--workspace-root" => {
                idx += 1;
                workspace_root = next_value(&args, idx, "--workspace-root")?.into();
            }
            "--tests-root" => {
                idx += 1;
                tests_root = next_value(&args, idx, "--tests-root")?.into();
            }
            "--manifest" => {
                idx += 1;
                manifest_path = next_value(&args, idx, "--manifest")?.into();
            }
            "--validation-mode" => {
                idx += 1;
                let value = next_value(&args, idx, "--validation-mode")?;
                validation_mode = value.parse::<ValidationMode>()?;
            }
            other => return Err(format!("unknown argument `{other}`")),
        }
        idx += 1;
    }

    let config = DiscoveryConfig {
        workspace_root,
        tests_root,
        manifest_path,
        profile: if trace_inventory {
            TestProfile::Full
        } else {
            TestProfile::Fast
        },
        validation_mode,
    };
    match command.as_str() {
        "plan" => run_plan(&config, trace_inventory),
        "parse-only" => run_parse_only(&config),
        "syntax-smoke" => run_syntax_smoke(&config),
        "declaration-symbol" => run_declaration_symbol(&config),
        "type-elaboration" => run_type_elaboration(&config),
        "advanced-semantics" => run_advanced_semantics(&config),
        "formula-statement" => run_formula_statement(&config),
        "proof-verification" => run_proof_verification(&config),
        _ => unreachable!("command was validated above"),
    }
}

macro_rules! print_run_report {
    ($report:ident, $cases:literal $(, $rejections:expr)?) => {{
        for diagnostic in &$report.diagnostics {
            eprintln!("{diagnostic}");
        }

        println!($cases, $report.results.len());
        println!("passed: {}", $report.passed_count());
        $(println!("expected syntax rejections: {}", $rejections);)?
        println!("failed: {}", $report.failed_count());
        println!("errors: {}", $report.error_count());
        println!("warnings: {}", $report.warning_count());
    }};
}

fn run_syntax_smoke(config: &DiscoveryConfig) -> Result<ExitCode, String> {
    let report = run_syntax_smoke_corpus(config).map_err(|error| error.to_string())?;

    print_run_report!(
        report,
        "syntax-smoke cases: {}",
        report.expected_rejection_count()
    );

    if report.error_count() > 0 {
        Ok(ExitCode::from(1))
    } else {
        Ok(ExitCode::SUCCESS)
    }
}

fn run_plan(config: &DiscoveryConfig, trace_inventory: bool) -> Result<ExitCode, String> {
    let plan = build_test_plan(config).map_err(|error| error.to_string())?;

    for diagnostic in &plan.diagnostics {
        eprintln!("{diagnostic}");
    }

    print_plan_report(&plan);

    if plan.error_count() > 0 {
        return Ok(ExitCode::from(1));
    }
    if trace_inventory {
        let root = mizar_test::path_rules::absolute_from(
            &env::current_dir().map_err(|error| error.to_string())?,
            &config.workspace_root,
        );
        let requirements = plan.manifest.by_id();
        println!("trace inventory (all profiles, metadata only)");
        for row in &plan.coverage_report.requirements {
            let missing = row
                .missing_shapes
                .iter()
                .map(|shape| shape.as_str())
                .collect::<Vec<_>>();
            println!(
                "trace requirement {:?} stage={} stored={} tests={} missing={missing:?}",
                row.id.0,
                row.stage,
                row.stored_status.as_str(),
                requirements[&row.id].tests.len()
            );
        }
        for case in &plan.cases {
            let expected = &case.expectation;
            let path = case.expectation_path.strip_prefix(&root).ok();
            let mut linked = Vec::new();
            let mut unlisted = Vec::new();
            for id in &expected.spec_refs {
                if path.is_some_and(|path| requirements[id].tests.iter().any(|test| test == path)) {
                    linked.push(&id.0);
                } else {
                    unlisted.push(&id.0);
                }
            }
            println!(
                "trace case {:?} stage={} tags={:?} outcome={} phase={} category={:?} reason={:?} detail={:?} codes={:?} linked={linked:?} unlisted={unlisted:?}",
                case.id.0,
                expected.stage,
                expected.tags,
                expected.expected_outcome,
                expected.expected_phase.map_or("-", |phase| phase.as_str()),
                expected.failure_category.as_deref().unwrap_or(""),
                expected.rejection_reason.as_deref().unwrap_or(""),
                expected.stable_detail_key.as_deref().unwrap_or(""),
                expected.diagnostic_codes,
            );
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn print_plan_report(plan: &TestPlan) {
    println!("test cases: {}", plan.cases.len());
    println!("requirements: {}", plan.manifest.requirements.len());
    println!("errors: {}", plan.error_count());
    println!("warnings: {}", plan.warning_count());
    println!("coverage stages: {}", plan.coverage_report.stages.len());
    for stage in &plan.coverage_report.stages {
        println!(
            "coverage stage {}: requirements={} covered={} partial={} planned={} deferred={} obsolete={} missing_shapes={}",
            stage.stage.as_str(),
            stage.requirements,
            stage.covered,
            stage.partial,
            stage.planned,
            stage.deferred,
            stage.obsolete,
            stage.missing_shapes
        );
    }
    let mix = &plan.coverage_report.pass_fail_mix;
    println!(
        "pass/fail mix: pass={} fail={} total={} target_pass={} target_fail={}",
        mix.pass, mix.fail, mix.total, mix.target_pass_percent, mix.target_fail_percent
    );
    let matrix = &plan.coverage_report.architecture22_matrix;
    let planned = matrix
        .scenarios
        .iter()
        .map(|scenario| scenario.planned)
        .sum::<usize>();
    let active = matrix
        .scenarios
        .iter()
        .map(|scenario| scenario.active)
        .sum::<usize>();
    println!(
        "architecture22 matrix: scenarios={} planned={} active={} missing={}",
        matrix.scenarios.len(),
        planned,
        active,
        matrix.missing_scenarios.len()
    );
    for scenario in &matrix.scenarios {
        if scenario.planned == 0 && scenario.active == 0 {
            continue;
        }
        println!(
            "architecture22 scenario {}: class={} planned={} active={}",
            scenario.scenario_id, scenario.equivalence_class, scenario.planned, scenario.active
        );
    }
}

fn run_parse_only(config: &DiscoveryConfig) -> Result<ExitCode, String> {
    let report = run_parse_only_corpus(config).map_err(|error| error.to_string())?;

    print_run_report!(report, "parse-only cases: {}");

    if report.error_count() > 0 {
        Ok(ExitCode::from(1))
    } else {
        Ok(ExitCode::SUCCESS)
    }
}

fn run_declaration_symbol(config: &DiscoveryConfig) -> Result<ExitCode, String> {
    let report = run_declaration_symbol_corpus(config).map_err(|error| error.to_string())?;

    print_run_report!(report, "declaration-symbol cases: {}");

    if report.error_count() > 0 {
        Ok(ExitCode::from(1))
    } else {
        Ok(ExitCode::SUCCESS)
    }
}

fn run_advanced_semantics(config: &DiscoveryConfig) -> Result<ExitCode, String> {
    let report = run_advanced_semantics_corpus(config).map_err(|error| error.to_string())?;

    print_run_report!(report, "advanced-semantics cases: {}");

    if report.error_count() > 0 {
        Ok(ExitCode::from(1))
    } else {
        Ok(ExitCode::SUCCESS)
    }
}

fn run_type_elaboration(config: &DiscoveryConfig) -> Result<ExitCode, String> {
    let report = run_type_elaboration_corpus(config).map_err(|error| error.to_string())?;

    print_run_report!(report, "type-elaboration cases: {}");

    if report.error_count() > 0 {
        Ok(ExitCode::from(1))
    } else {
        Ok(ExitCode::SUCCESS)
    }
}

fn run_formula_statement(config: &DiscoveryConfig) -> Result<ExitCode, String> {
    let report = run_formula_statement_corpus(config).map_err(|error| error.to_string())?;

    print_run_report!(report, "formula-statement cases: {}");

    if report.error_count() > 0 {
        Ok(ExitCode::from(1))
    } else {
        Ok(ExitCode::SUCCESS)
    }
}

fn run_proof_verification(config: &DiscoveryConfig) -> Result<ExitCode, String> {
    let report = run_proof_verification_corpus(config).map_err(|error| error.to_string())?;

    print_run_report!(report, "proof-verification cases: {}");

    if report.error_count() > 0 {
        Ok(ExitCode::from(1))
    } else {
        Ok(ExitCode::SUCCESS)
    }
}

fn usage() -> String {
    "usage: mizar-test <plan [--trace-inventory]|parse-only|syntax-smoke|declaration-symbol|type-elaboration|formula-statement|proof-verification|advanced-semantics> [--tests-root tests] [--manifest tests/coverage/spec_trace.toml] [--workspace-root .] [--validation-mode metadata|development|release]".to_owned()
}

fn next_value(args: &[String], idx: usize, name: &str) -> Result<String, String> {
    args.get(idx)
        .cloned()
        .ok_or_else(|| format!("missing value for `{name}`"))
}

#[test]
fn run_report_preserves_stream_order_and_syntax_rejections() {
    use mizar_test::SyntaxSmokeCaseStatus::{ExpectedSyntaxRejection, Failed, Passed};
    use mizar_test::{
        ParseOnlyRunReport, SyntaxSmokeCaseResult, SyntaxSmokeRunReport, TestCaseId,
        ValidationDiagnostic,
    };

    // Capture both print macros in one sequence so stream switches are observable.
    let mut lines = Vec::new();
    macro_rules! eprintln {
        ($($arg:tt)*) => { lines.push(format!("stderr {}", format_args!($($arg)*))) };
    }
    macro_rules! println {
        ($($arg:tt)*) => { lines.push(format!("stdout {}", format_args!($($arg)*))) };
    }

    let syntax = SyntaxSmokeRunReport {
        results: [
            Passed,
            Passed,
            Passed,
            ExpectedSyntaxRejection,
            Failed,
            Failed,
        ]
        .into_iter()
        .map(|status| SyntaxSmokeCaseResult {
            id: TestCaseId(String::new()),
            expectation_path: PathBuf::new(),
            status,
            actual_diagnostic_codes: vec![],
        })
        .collect(),
        diagnostics: vec![],
    };
    print_run_report!(
        syntax,
        "syntax-smoke cases: {}",
        syntax.expected_rejection_count()
    );
    let parse = ParseOnlyRunReport {
        results: vec![],
        diagnostics: vec![
            ValidationDiagnostic::warning("b", "case", "W", "", "first"),
            ValidationDiagnostic::error("a", "case", "E", "", "second"),
            ValidationDiagnostic::warning("a", "case", "W", "", "third"),
        ],
    };
    print_run_report!(parse, "parse-only cases: {}");
    assert_eq!(
        lines,
        [
            "stdout syntax-smoke cases: 6",
            "stdout passed: 3",
            "stdout expected syntax rejections: 1",
            "stdout failed: 2",
            "stdout errors: 0",
            "stdout warnings: 0",
            "stderr warning[W] b: first",
            "stderr error[E] a: second",
            "stderr warning[W] a: third",
            "stdout parse-only cases: 0",
            "stdout passed: 0",
            "stdout failed: 0",
            "stdout errors: 1",
            "stdout warnings: 2",
        ]
    );
}
