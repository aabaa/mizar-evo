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
    smtlib_encoder::{SmtLibAssertionItem, SmtLibDialect, SmtLibEncodingOutput, encode_smtlib},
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
    produce_isolated(
        executable,
        problem,
        expected_target,
        limits,
        BackendCancellationToken::new(),
    )
}

fn produce_isolated(
    executable: &Path,
    problem: &AtpProblem,
    expected_target: &AtpTargetBinding,
    limits: BackendResourceLimits,
    cancellation: BackendCancellationToken,
) -> Result<SmtModelOutcome, String> {
    if problem.target_binding() != expected_target || !executable.is_absolute() {
        return Err(
            "CVC5 model extraction requires the exact target and an absolute executable".into(),
        );
    }
    let output =
        encode_smtlib(problem, SmtLibDialect::Uninterpreted).map_err(|error| error.to_string())?;
    let mut input = model_input(executable, problem, limits, cancellation)?;
    probe_version(executable, &input)?;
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

    let (mut values, queries) = model_queries(problem, &output);
    let mut model_text = format!("(set-option :produce-models true)\n{}", output.text());
    append_queries(&mut model_text, &queries);
    set_input(&mut input, model_text);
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

fn model_input(
    executable: &Path,
    problem: &AtpProblem,
    limits: BackendResourceLimits,
    cancellation: BackendCancellationToken,
) -> Result<BackendRunInput, String> {
    if cancellation.is_cancelled() {
        return Err("CVC5 model extraction cancelled".into());
    }
    if limits.has_required_unsupported_limits() {
        return Err("required CVC5 resource limit is unsupported".into());
    }
    Ok(BackendRunInput::new(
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
        cancellation,
    ))
}

fn probe_version(executable: &Path, input: &BackendRunInput) -> Result<(), String> {
    let probe = BackendVersionProbe::new(
        executable,
        vec!["--version".into()],
        input.resource_limits.wall_timeout(),
    )
    .map_err(|error| error.to_string())?;
    let version = run_version_probe(&probe, input);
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
    Ok(())
}

type ModelQueries = BTreeMap<String, (AtpSymbolName, AtpDeclarationKind)>;

fn model_queries(
    problem: &AtpProblem,
    output: &SmtLibEncodingOutput,
) -> (BTreeMap<AtpSymbolName, Option<SmtModelValue>>, ModelQueries) {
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
    (values, queries)
}

fn append_queries(text: &mut String, queries: &ModelQueries) {
    if !queries.is_empty() {
        text.push_str("(get-value (");
        text.push_str(
            &queries
                .keys()
                .map(String::as_str)
                .collect::<Vec<_>>()
                .join(" "),
        );
        text.push_str("))\n");
    }
}

fn set_input(input: &mut BackendRunInput, text: String) {
    let encoded = &mut input.encoded_problem;
    encoded.input_text = text.into_bytes();
    encoded.input_hash = hash_input(
        encoded.concrete_format,
        &encoded.logic_profile_name,
        &encoded.logic_fragment,
        &encoded.input_text,
    );
}

/// Explicit opt-in finite incremental batches; failures retry isolated extraction.
/// Only consecutive matching dependency contexts share a child, at most sixteen.
pub fn produce_cvc5_models(
    executable: &Path,
    problems: &[(&AtpProblem, &AtpTargetBinding)],
    limits: BackendResourceLimits,
    cancellation: BackendCancellationToken,
) -> Result<Vec<SmtModelOutcome>, String> {
    if !executable.is_absolute()
        || problems
            .iter()
            .any(|(problem, target)| problem.target_binding() != *target)
    {
        return Err(
            "CVC5 model extraction requires the exact target and an absolute executable".into(),
        );
    }
    if limits.has_required_unsupported_limits() || cancellation.is_cancelled() {
        return Err("CVC5 batching cancelled or required resource limit unsupported".into());
    }
    let outputs = problems
        .iter()
        .map(|(problem, _)| {
            encode_smtlib(problem, SmtLibDialect::Uninterpreted).map_err(|error| error.to_string())
        })
        .collect::<Result<Vec<_>, _>>()?;
    let parts = outputs
        .iter()
        .map(context_parts)
        .collect::<Result<Vec<_>, _>>()?;
    let mut outcomes = Vec::with_capacity(problems.len());
    let mut start = 0;
    while start < problems.len() {
        let first = problems[start].0;
        let mut end = start + 1;
        while end < problems.len() && end - start < 16 {
            let next = problems[end].0;
            if first.logic_profile() != next.logic_profile()
                || first.declarations() != next.declarations()
                || first.axioms() != next.axioms()
                || first.symbol_map() != next.symbol_map()
                || first.provenance() != next.provenance()
                || parts[start].0 != parts[end].0
                || problems[start..end]
                    .iter()
                    .any(|(_, target)| *target == problems[end].1)
            {
                break;
            }
            end += 1;
        }
        let batch = produce_batch(
            executable,
            &problems[start..end],
            &outputs[start..end],
            &parts[start..end],
            limits.clone(),
            cancellation.clone(),
        );
        if cancellation.is_cancelled() {
            return Err("CVC5 model extraction cancelled".into());
        }
        match batch {
            Ok(batch) => outcomes.extend(batch),
            Err(_) => {
                for (problem, target) in &problems[start..end] {
                    outcomes.push(produce_isolated(
                        executable,
                        problem,
                        target,
                        limits.clone(),
                        cancellation.clone(),
                    )?);
                }
            }
        }
        start = end;
    }
    if cancellation.is_cancelled() {
        return Err("CVC5 model extraction cancelled".into());
    }
    Ok(outcomes)
}

fn context_parts(output: &SmtLibEncodingOutput) -> Result<(&str, &str), String> {
    let label = output
        .assertion_labels()
        .iter()
        .find(|label| {
            matches!(
                label.item(),
                SmtLibAssertionItem::TypeGuard(_)
                    | SmtLibAssertionItem::Property(_)
                    | SmtLibAssertionItem::NegatedConjecture(_)
            )
        })
        .ok_or("missing local CVC5 assertion")?;
    let suffix = format!(":named {}))", label.label());
    let mut offset = 0;
    for line in output.text().split_inclusive('\n') {
        if line.trim_end_matches('\n').ends_with(&suffix) {
            let (common, local) = output.text().split_at(offset);
            return Ok((
                common,
                local
                    .strip_suffix("(check-sat)\n")
                    .ok_or("missing CVC5 check-sat suffix")?,
            ));
        }
        offset += line.len();
    }
    Err("missing canonical CVC5 local assertion".into())
}

fn produce_batch(
    executable: &Path,
    problems: &[(&AtpProblem, &AtpTargetBinding)],
    outputs: &[SmtLibEncodingOutput],
    parts: &[(&str, &str)],
    limits: BackendResourceLimits,
    cancellation: BackendCancellationToken,
) -> Result<Vec<SmtModelOutcome>, String> {
    let mut input = model_input(executable, problems[0].0, limits, cancellation)?;
    input.command.args.push("--incremental".into());
    probe_version(executable, &input)?;
    let all = (0..problems.len()).collect::<Vec<_>>();
    let make_text = |indices: &[usize], models: bool| {
        let mut text = String::new();
        if models {
            text.push_str("(set-option :produce-models true)\n");
        }
        text.push_str(parts[0].0);
        for &index in indices {
            text.push_str(&format!(
                "(push 1)\n(echo \"mizar-model-{index}-begin\")\n{}(check-sat)\n",
                parts[index].1
            ));
            if models {
                append_queries(
                    &mut text,
                    &model_queries(problems[index].0, &outputs[index]).1,
                );
            }
            text.push_str(&format!("(echo \"mizar-model-{index}-end\")\n(pop 1)\n"));
        }
        text
    };
    set_input(&mut input, make_text(&all, false));
    let first = run_backend(input.clone());
    let statuses = framed_output(checked_stdout(&first)?, &all)?;
    let mut sat = Vec::new();
    let mut outcomes = Vec::with_capacity(problems.len());
    for (index, status) in statuses.iter().enumerate() {
        outcomes.push(match status.trim() {
            "sat" => {
                sat.push(index);
                SmtModelOutcome::Unknown
            }
            "unsat" => SmtModelOutcome::Unsat,
            "unknown" => SmtModelOutcome::Unknown,
            _ => return Err("unexpected CVC5 batch satisfiability output".into()),
        });
    }
    if !sat.is_empty() {
        set_input(&mut input, make_text(&sat, true));
        let second = run_backend(input);
        let models = framed_output(checked_stdout(&second)?, &sat)?;
        for (&index, text) in sat.iter().zip(models) {
            let (mut values, queries) = model_queries(problems[index].0, &outputs[index]);
            for (symbol, value) in decode_values(&text, &queries)? {
                values.insert(symbol, Some(value));
            }
            outcomes[index] = SmtModelOutcome::Sat(SmtModel {
                problem: Box::new(problems[index].0.clone()),
                values,
            });
        }
    }
    Ok(outcomes)
}

fn framed_output(text: &str, indices: &[usize]) -> Result<Vec<String>, String> {
    let mut lines = text.trim().lines();
    let mut frames = Vec::with_capacity(indices.len());
    for index in indices {
        let begin = format!("\"mizar-model-{index}-begin\"");
        let end = format!("\"mizar-model-{index}-end\"");
        if lines.next() != Some(begin.as_str()) {
            return Err("missing or reordered CVC5 batch frame".into());
        }
        let mut frame = String::new();
        loop {
            let line = lines.next().ok_or("incomplete CVC5 batch frame")?;
            if line == end {
                break;
            }
            frame.push_str(line);
            frame.push('\n');
        }
        frames.push(frame);
    }
    if lines.next().is_some() {
        return Err("extra CVC5 batch output".into());
    }
    Ok(frames)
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
