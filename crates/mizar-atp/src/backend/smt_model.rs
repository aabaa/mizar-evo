//! Pinned CVC5 values over the existing uninterpreted encoding.
//! Values are abstract, partial and always unvalidated source projections.

use super::{
    BackendCancellationToken, BackendCommand, BackendExitStatus, BackendIoMode, BackendKind,
    BackendProfile, BackendProfileId, BackendResourceLimits, BackendRunId, BackendRunInput,
    BackendRunResult, BackendStreamCapture, BackendTermination, BackendVersionProbe,
    EncodedBackendProblem, hash_input, run_backend, run_version_probe,
};
use crate::{
    problem::{AtpDeclarationKind, AtpProblem, AtpSymbolName, AtpTargetBinding, ConcreteFormat},
    smtlib_encoder::{SmtLibDialect, encode_smtlib},
};
use std::{collections::BTreeMap, path::Path};

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SmtModelValue {
    Bool(bool),
    /// An abstract element of exactly the encoder's `mizar_universe` sort.
    UniverseElement(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SmtModelValidation {
    Unvalidated,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SmtModel {
    problem: Box<AtpProblem>,
    values: BTreeMap<AtpSymbolName, Option<SmtModelValue>>,
}

impl SmtModel {
    /// The exact retained problem owns source identities and provenance.
    pub fn problem(&self) -> &AtpProblem {
        &self.problem
    }

    /// Every emitted binding is present; unsupported interpretations are `None`.
    pub fn values(&self) -> &BTreeMap<AtpSymbolName, Option<SmtModelValue>> {
        &self.values
    }

    pub const fn validation(&self) -> SmtModelValidation {
        SmtModelValidation::Unvalidated
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SmtModelOutcome {
    Sat(SmtModel),
    Unsat,
    Unknown,
    Timeout,
}

/// Runs CVC5 1.1.2 with a bounded version probe and up to two bounded solves.
/// A probe failure, including its timeout, is an error; solve timeouts are explicit.
/// SAT values never establish a concrete counterexample or proof status.
pub fn produce_cvc5_model(
    executable: &Path,
    problem: &AtpProblem,
    expected_target: &AtpTargetBinding,
    limits: BackendResourceLimits,
) -> Result<SmtModelOutcome, String> {
    if problem.target_binding() != expected_target || !executable.is_absolute() {
        return Err(
            "CVC5 model extraction requires the exact target and an absolute executable".into(),
        );
    }
    let output =
        encode_smtlib(problem, SmtLibDialect::Uninterpreted).map_err(|error| error.to_string())?;
    let mut input = BackendRunInput::new(
        BackendRunId::new("cvc5-model").map_err(|error| error.to_string())?,
        EncodedBackendProblem::encode(problem, ConcreteFormat::SmtLib)?,
        BackendProfile::new(
            BackendProfileId::new("cvc5-model-1.1.2").map_err(|error| error.to_string())?,
            BackendKind::new("cvc5").map_err(|error| error.to_string())?,
            ConcreteFormat::SmtLib,
        ),
        BackendCommand::new(executable, vec!["--lang=smt2".into()])
            .map_err(|error| error.to_string())?,
        limits,
        BackendIoMode::Stdin,
        BackendCancellationToken::new(),
    );
    if input.resource_limits.has_required_unsupported_limits() {
        return Err("required CVC5 resource limit is unsupported".into());
    }
    let probe = BackendVersionProbe::new(
        executable,
        vec!["--version".into()],
        input.resource_limits.wall_timeout(),
    )
    .map_err(|error| error.to_string())?;
    let version = run_version_probe(&probe, &input);
    if !version.success()
        || !complete(version.stdout())
        || !complete(version.stderr())
        || !version
            .exit_status()
            .is_some_and(BackendExitStatus::success)
        || std::str::from_utf8(version.stdout().retained_bytes())
            .ok()
            .and_then(|text| text.lines().next())
            != Some("This is cvc5 version 1.1.2")
    {
        return Err("CVC5 model extraction requires a complete successful CVC5 1.1.2 probe".into());
    }
    let first = run_backend(input.clone());
    if first.termination() == BackendTermination::Timeout {
        return Ok(SmtModelOutcome::Timeout);
    }
    match checked_stdout(&first)?.trim() {
        "unsat" => return Ok(SmtModelOutcome::Unsat),
        "unknown" => return Ok(SmtModelOutcome::Unknown),
        "sat" => {}
        _ => return Err("unexpected CVC5 satisfiability output".into()),
    }

    let mut values = BTreeMap::new();
    let mut queries = BTreeMap::new();
    for binding in output.symbol_bindings() {
        values.insert(binding.atp_symbol().clone(), None);
        if let Some(declaration) = problem.declarations().iter().find(|declaration| {
            declaration.symbol() == binding.atp_symbol()
                && declaration.arity() == 0
                && matches!(
                    declaration.kind(),
                    AtpDeclarationKind::Function | AtpDeclarationKind::Predicate
                )
        }) {
            queries.insert(
                binding.smtlib_symbol().to_owned(),
                (binding.atp_symbol().clone(), declaration.kind()),
            );
        }
    }
    let mut model_input = format!("(set-option :produce-models true)\n{}", output.text());
    if !queries.is_empty() {
        model_input.push_str("(get-value (");
        model_input.push_str(
            &queries
                .keys()
                .map(String::as_str)
                .collect::<Vec<_>>()
                .join(" "),
        );
        model_input.push_str("))\n");
    }
    let encoded = &mut input.encoded_problem;
    encoded.input_text = model_input.into_bytes();
    encoded.input_hash = hash_input(
        encoded.concrete_format,
        &encoded.logic_profile_name,
        &encoded.logic_fragment,
        &encoded.input_text,
    );
    let second = run_backend(input);
    if second.termination() == BackendTermination::Timeout {
        return Ok(SmtModelOutcome::Timeout);
    }
    let text = checked_stdout(&second)?;
    if text.trim() == "unknown" {
        return Ok(SmtModelOutcome::Unknown);
    }
    for (symbol, value) in decode_values(text, &queries)? {
        values.insert(symbol, Some(value));
    }
    Ok(SmtModelOutcome::Sat(SmtModel {
        problem: Box::new(problem.clone()),
        values,
    }))
}

fn complete(capture: &BackendStreamCapture) -> bool {
    !capture.truncated() && !capture.incomplete()
}

fn checked_stdout(result: &BackendRunResult) -> Result<&str, String> {
    if result.termination() != BackendTermination::Exited
        || !result.child_reaped()
        || !result.exit_status().is_some_and(BackendExitStatus::success)
        || !complete(result.stdout())
        || !complete(result.stderr())
    {
        return Err("CVC5 solve did not exit successfully with complete output".into());
    }
    std::str::from_utf8(result.stdout().retained_bytes()).map_err(|error| error.to_string())
}

fn decode_values(
    text: &str,
    queries: &BTreeMap<String, (AtpSymbolName, AtpDeclarationKind)>,
) -> Result<BTreeMap<AtpSymbolName, SmtModelValue>, String> {
    let separated = text.replace('(', " ( ").replace(')', " ) ");
    let mut tokens = separated.split_whitespace();
    expect_token(&mut tokens, "sat")?;
    let mut values = BTreeMap::new();
    if !queries.is_empty() {
        expect_token(&mut tokens, "(")?;
        for _ in 0..queries.len() {
            expect_token(&mut tokens, "(")?;
            let (symbol, kind) = tokens
                .next()
                .and_then(|name| queries.get(name))
                .ok_or("missing or foreign CVC5 model symbol")?;
            let value = match kind {
                AtpDeclarationKind::Predicate => match tokens.next() {
                    Some("true") => SmtModelValue::Bool(true),
                    Some("false") => SmtModelValue::Bool(false),
                    _ => return Err("CVC5 predicate value must be Bool".into()),
                },
                AtpDeclarationKind::Function => {
                    expect_token(&mut tokens, "(")?;
                    expect_token(&mut tokens, "as")?;
                    let element = tokens.next().ok_or("missing CVC5 universe element")?;
                    if !element
                        .strip_prefix("@mizar_universe_")
                        .is_some_and(|index| {
                            !index.is_empty() && index.bytes().all(|byte| byte.is_ascii_digit())
                        })
                    {
                        return Err("invalid CVC5 universe element".into());
                    }
                    expect_token(&mut tokens, "mizar_universe")?;
                    expect_token(&mut tokens, ")")?;
                    SmtModelValue::UniverseElement(element.to_owned())
                }
                _ => return Err("unsupported CVC5 query declaration".into()),
            };
            expect_token(&mut tokens, ")")?;
            if values.insert(symbol.clone(), value).is_some() {
                return Err("duplicate CVC5 model symbol".into());
            }
        }
        expect_token(&mut tokens, ")")?;
    }
    if tokens.next().is_some() {
        return Err("trailing CVC5 model output".into());
    }
    Ok(values)
}

fn expect_token<'a>(
    tokens: &mut impl Iterator<Item = &'a str>,
    expected: &str,
) -> Result<(), String> {
    if tokens.next() == Some(expected) {
        Ok(())
    } else {
        Err(format!("expected `{expected}` in CVC5 output"))
    }
}

#[cfg(all(test, unix))]
mod tests;
