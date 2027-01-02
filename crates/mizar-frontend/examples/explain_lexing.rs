//! Inspect the final tokens of one import-free source and their parser uses.
use mizar_frontend::{
    lexical_env::{
        FrontendLexicalEnvironmentError, LexicalEnvironmentRequest, LexicalSummaryProvider,
        ModuleId, ResolvedImports, build_active_lexical_environment,
    },
    lexing::{TokenKind, TokenizeRequest, tokenize},
    parsing::{MizarParserSeam, ParseRequest, ParserInputs, ParserSeam},
    preprocess::preprocess,
    source::{register_source_unit, source_unit_from_loaded},
    span_bridge::{LexerByteSpan, SpanBridge, SpanBridgeError},
};
use mizar_lexer::{
    ActiveOperatorMetadata, LocalOperatorDeclaration, SourcePreprocessMapSegment,
    module_source_name_from_path,
};
use mizar_session::{
    DiskSourceLoader, Edition, InMemorySessionIdAllocator, LoadingMapSegment, ModulePath,
    PackageId, SessionIdAllocator, SnapshotRegistry, SourceInput, SourceOriginInput, SourceRange,
    TextRange, ToolchainInfo, WorkspaceRoot, hash_text, normalize_path,
};
use mizar_syntax::SurfaceNodeKind;
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    io::{self, Write},
    path::Path,
};

struct NoImports;

impl LexicalSummaryProvider for NoImports {
    fn resolve_imports(
        &self,
        request: &LexicalEnvironmentRequest<'_>,
    ) -> Result<ResolvedImports, FrontendLexicalEnvironmentError> {
        if !request.import_stubs.is_empty() {
            return Err(FrontendLexicalEnvironmentError::ProviderUnavailable {
                message: "this example supports only sources without imports".into(),
            });
        }
        Ok(ResolvedImports {
            imports: vec![],
            summaries: vec![],
            diagnostics: vec![],
        })
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let package = args.next().ok_or("expected package name and source path")?;
    let name = args.next().ok_or("expected source path under src/")?;
    let query = args.next().unwrap_or_else(|| "*".into());
    if args.next().is_some() {
        return Err("expected one query, or - for interactive input".into());
    }

    let path = Path::new(&name).canonicalize()?;
    let root = path
        .ancestors()
        .find(|p| p.ends_with("src"))
        .and_then(Path::parent)
        .ok_or("expected PACKAGE/src/MODULE.miz")?;
    let normalized_path = normalize_path(root, &path)?;
    let module = module_source_name_from_path(&package, &format!("{package}/{normalized_path}"))?;
    let input = SourceInput {
        package_id: PackageId::new(package),
        module_path: ModulePath::new(module.namespace_components.join(".")),
        normalized_path,
        edition: Edition::new("2026"),
        origin: SourceOriginInput::Disk { path: path.clone() },
    };
    // Standalone syntax snapshot. No dependencies, lockfile or verifier configuration.
    let registry = SnapshotRegistry::new();
    let (snapshot, _lease, mut loaded) = registry.load_snapshot(
        InMemorySessionIdAllocator::new().next_request_id()?,
        (
            WorkspaceRoot::new(root.to_string_lossy()),
            vec![],
            hash_text(""),
            ToolchainInfo::new("mizar-frontend/explain_lexing"),
            hash_text(""),
        ),
        vec![(DiskSourceLoader::new(root), input)],
    )?;
    let source = source_unit_from_loaded(loaded.pop().ok_or("missing source")?.0, path);

    let id = source.source_id;
    let mut bridge = SpanBridge::new();
    register_source_unit(&mut bridge, &source)?;
    let pre = preprocess(&source, &mut bridge)?;
    let active = build_active_lexical_environment(
        &LexicalEnvironmentRequest {
            source_id: id,
            import_stubs: &pre.import_stubs,
            edition: source.edition.clone(),
        },
        &NoImports,
    )?;
    let env = &active.environment;
    let plan = ParserInputs::from_active_environment(source.edition.clone(), env)
        .string_required_positions
        .parser_lexing_plan(pre.lexical_text.as_str());
    let stream = tokenize(
        TokenizeRequest::with_plan(&pre, env, plan)
            .with_current_module(ModuleId::new(source.module_path.as_str())),
        &bridge,
    )?;
    let tokens = stream.tokens();
    if tokens
        .iter()
        .any(|t| t.kind == TokenKind::ReservedWord && &*t.text == "import")
    {
        return Err("import outside a recognized prelude".into());
    }
    let locals = stream.local_declarations();
    let activation = |start| {
        bridge
            .lexical_span(id, LexerByteSpan { start, end: start })
            .map(|m| m.primary.start)
    };
    let inputs = ParserInputs::try_from_active_environment_and_local_declarations(
        source.edition.clone(),
        env,
        locals,
        activation,
    )?;

    // A disk source without a loading map was loaded byte-for-byte.
    let original = |start, end| -> Result<TextRange, SpanBridgeError> {
        let loaded = TextRange::new(start, end);
        match &source.loading_map {
            Some(map) => Ok(map.original_range_for_loaded(id, loaded)?.original),
            None => Ok(loaded),
        }
    };
    let location = |r: SourceRange| -> Result<String, SpanBridgeError> {
        let bytes = original(r.start, r.end)?;
        Ok(format!("{}..{}", bytes.start, bytes.end))
    };
    let declaration = |span| location(bridge.lexical_span(id, span)?.primary);
    let point = |offset| original(offset, offset).map(|p| p.start);

    // Consumers can close a long listing early. Propagate write failures without panicking.
    macro_rules! emit {
        ($($arg:tt)*) => { writeln!(io::stdout(), $($arg)*)? }
    }
    let text = &source.source_text;
    let len = point(text.len())?;
    let snapshot_id = snapshot.id.to_published_schema_string()?;
    emit!("{} snapshot={snapshot_id}", source.module_path);
    emit!(
        "environment={:016x} import-stubs={} tokens={} original-bytes={len}",
        active.fingerprint.get(),
        pre.import_stubs.len(),
        tokens.len()
    );
    for d in &locals.user_symbols {
        let at = declaration(d.declared_at.into())?;
        let from = point(activation(d.activation_start)?)?;
        emit!(
            "symbol {:?} {:?} {} at {at} active-from={from}",
            d.spelling,
            d.kind,
            d.symbol_id.as_str()
        );
    }
    // A collected declaration may have no active functor of the required arity.
    let metadata = env.visible_operator_metadata_at(usize::MAX, locals);
    let matches = |d: &LocalOperatorDeclaration, m: &ActiveOperatorMetadata| {
        m.declared_at == d.declared_at
            && Some(m.operator) == d.operator
            && m.spelling == d.spelling
            && m.activation_start == d.activation_start
            && m.source_module == d.source_module
    };
    let mut operators = Vec::new();
    for d in &locals.operator_declarations {
        let at = declaration(d.declared_at.into())?;
        operators.push((at.clone(), d));
        let Some(op) = d.operator else {
            emit!("operator {:?} at {at} missing metadata", d.spelling);
            continue;
        };
        let listed = metadata.iter().any(|m| matches(d, m));
        let from = point(activation(d.activation_start)?)?;
        emit!(
            "operator {:?} at {at} {:?} precedence={} boundary={from} listed={listed}",
            d.spelling,
            op.fixity,
            op.precedence
        );
    }
    for f in &inputs.operator_fixity.entries {
        let from = point(f.active_from)?;
        emit!(
            "parser input {:?} {:?} precedence={} active-from={from}",
            f.spelling,
            f.fixity,
            f.precedence
        );
    }

    let parsed = MizarParserSeam.parse(ParseRequest::new(&stream, inputs));
    for d in &pre.diagnostics {
        let at = location(d.primary)?;
        emit!("preprocess {:?} {at} {:?}", d.kind, d.message);
    }
    for d in &stream.diagnostics {
        emit!("lex {:?} {} {:?}", d.kind, location(d.primary)?, d.message);
    }
    for d in &parsed.diagnostics {
        let at = location(d.primary)?;
        emit!("parse {:?} {at} {:?}", d.code, d.message);
    }

    // Root also stores a flat token list. Only direct grammar edges describe a use.
    let mut parents = vec![vec![]; parsed.ast.as_ref().map_or(0, |ast| ast.nodes().len())];
    if let Some(ast) = &parsed.ast {
        for node in ast.node_views().filter(|n| Some(n.id()) != ast.root()) {
            for &child in node.children() {
                parents[child.index()].push(node);
            }
        }
    }
    let direct_parents = |i: usize, reject_recovered: bool| {
        let ast = parsed.ast.as_ref()?;
        let leaf = ast.node_view(*ast.token_nodes().get(i)?)?;
        if reject_recovered && leaf.is_recovered() {
            return None;
        }
        let token = &tokens[i];
        (leaf.range() == token.span && leaf.as_token()?.text == token.text)
            .then(|| &parents[leaf.id().index()])
    };
    let ranges = tokens
        .iter()
        .map(|t| original(t.span.start, t.span.end))
        .collect::<Result<Vec<_>, _>>()?;
    let segments = &pre.source_map.preprocess_map.segments;
    let token_metadata = |i: usize| {
        let token = &tokens[i];
        let span = token.span;
        // Only unchanged segments support a direct inverse into lexical coordinates.
        let offset = segments.iter().find_map(|segment| match segment {
            SourcePreprocessMapSegment::Original { lexical, source }
                if source.start <= span.start && span.end <= source.end =>
            {
                Some(lexical.start + (span.start - source.start))
            }
            _ => None,
        });
        offset.map(|pos| (pos, env.operator_metadata_at(&token.text, pos, locals)))
    };
    let explain_token = |i: usize,
                         metadata: Option<(usize, Vec<ActiveOperatorMetadata>)>|
     -> Result<(), Box<dyn Error>> {
        let token = &tokens[i];
        let span = token.span;
        let TextRange { start, end } = ranges[i];
        emit!("#{i} {start}..{end} {:?} {:?}", token.kind, token.text);
        if let Some((pos, available)) = metadata {
            let visible = env.user_symbols_at(&token.text, pos, locals);
            let symbols: Vec<_> = visible.iter().map(|c| c.symbol_id.as_str()).collect();
            let mode = stream.parser_lexing_plan.context_at(pos).mode();
            let bound = stream
                .scope_view()
                .binding_overrides_symbol(&token.text, span.start);
            emit!("  lexical={pos} {mode:?} visible={symbols:?} binding={bound}");
            for m in available {
                let at = declaration(m.declared_at.into())?;
                let op = m.operator;
                emit!(
                    "  available {:?} precedence={} at {at}",
                    op.fixity,
                    op.precedence
                );
            }
        } else {
            emit!("  lexical position unavailable");
        }

        let Some(ast) = &parsed.ast else {
            emit!("  AST unavailable");
            return Ok(());
        };
        let Some(owners) = direct_parents(i, false) else {
            emit!("  parser token unavailable");
            return Ok(());
        };
        if owners.is_empty() {
            emit!("  no direct grammar parent");
        }
        for &parent in owners {
            let at = location(parent.range())?;
            let kind = parent.syntax_kind();
            emit!("  {kind:?} {at} recovered={}", parent.is_recovered());
            match parent.kind() {
                SurfaceNodeKind::InfixExpression(op) => {
                    emit!("    {:?} precedence={}", op.associativity, op.precedence);
                }
                SurfaceNodeKind::PrefixExpression(op) => {
                    emit!("    precedence={}", op.precedence)
                }
                SurfaceNodeKind::PostfixExpression(op) => {
                    emit!("    precedence={}", op.precedence)
                }
                _ => continue,
            };
            for &key in parent.children() {
                if let Some(n) = ast.node_view(key) {
                    let r = n.range();
                    let text = &text[r.start..r.end];
                    emit!("    {:?} {} {text:?}", n.syntax_kind(), location(r)?);
                }
            }
        }
        Ok(())
    };

    let explain = |i| explain_token(i, token_metadata(i));

    // Normal tokens have ordered ends. Keep overlap searches valid during recovery.
    let ordered_ends = ranges.is_sorted_by_key(|r| r.end);
    let show_range = |a, b| -> Result<(), Box<dyn Error>> {
        if a >= b || b > len {
            return Err("invalid original byte range".into());
        }
        emit!("bytes {a}..{b}");
        let first = if ordered_ends {
            ranges.partition_point(|r| r.end <= a)
        } else {
            0
        };
        let end = ranges.partition_point(|r| r.start < b);
        let mut hits = (first..end).filter(|&i| a < ranges[i].end).peekable();
        if hits.peek().is_none() {
            emit!("  no final token");
        }
        for i in hits {
            explain(i)?;
        }
        Ok(())
    };
    const QUERIES: &str = "*, #INDEX, START..END, ?SOURCE, =SPELLING, @START..END, \
                           parents@START..END, outermost@START..END#INDEX,..., \
                           slices@START..END#INDEX,..., fold@START..END#INDEX,.../pN or \
                           click@START..END#INDEX,.../pN/BYTE,...";
    let show = |q: &str| -> Result<(), Box<dyn Error>> {
        if q == "*" {
            for i in 0..tokens.len() {
                explain(i)?;
            }
        } else if let Some(index) = q.strip_prefix('#') {
            let i = index.parse::<usize>()?;
            let t = tokens.get(i).ok_or("unknown token index")?;
            let starts = source.line_map.line_starts();
            let line = starts.partition_point(|&s| s <= t.span.start);
            let excerpt = text[starts[line - 1]..].lines().next().unwrap_or_default();
            emit!("line {line} {excerpt:?}");
            explain(i)?;
        } else if let Some(needle) = q.strip_prefix('?').filter(|s| !s.is_empty()) {
            let mut matches = text.match_indices(needle).peekable();
            if matches.peek().is_none() {
                emit!("no source match");
            }
            for (start, _) in matches {
                let r = original(start, start + needle.len())?;
                show_range(r.start, r.end)?;
            }
        } else if let Some(spelling) = q.strip_prefix('=') {
            let mut hits = (0..tokens.len())
                .filter(|&i| &*tokens[i].text == spelling)
                .peekable();
            if hits.peek().is_none() {
                emit!("no final token");
            }
            for i in hits {
                explain(i)?;
            }
        } else if let Some((
            mode @ ("" | "parents" | "outermost" | "slices" | "fold" | "click"),
            at,
        )) = q.split_once('@')
        {
            let mut clicks = Vec::new();
            let at = if mode == "click" {
                let (at, offsets) = at.rsplit_once('/').ok_or("expected /BYTE,...")?;
                for offset in offsets.split(',') {
                    clicks.push(offset.parse::<usize>()?);
                }
                at
            } else {
                at
            };
            let (at, reopen) = if matches!(mode, "fold" | "click") {
                let (at, id) = at.split_once("/p").ok_or("expected /pN to reopen")?;
                (at, Some(id.parse::<usize>()?))
            } else {
                (at, None)
            };
            let slices = mode == "slices" || reopen.is_some();
            let (at, requested) = if mode == "outermost" || slices {
                let (at, indices) = at.split_once('#').ok_or("expected #INDEX,...")?;
                (at, Some(indices))
            } else {
                (at, None)
            };
            let mut hits = operators.iter().filter(|(range, _)| range == at);
            let &(_, d) = hits
                .next()
                .ok_or("expected an exact local operator range")?;
            if hits.next().is_some() {
                return Err("ambiguous local operator range".into());
            }
            let op = d.operator.ok_or("missing operator metadata")?;
            emit!(
                "selected {:?} at {at} {:?} precedence={} module={} boundary={}",
                d.spelling,
                op.fixity,
                op.precedence,
                d.source_module.as_str(),
                point(activation(d.activation_start)?)?
            );
            let mut visible = Vec::new();
            let mut hidden = Vec::new();
            let mut unknown = Vec::new();
            for (i, token) in tokens.iter().enumerate() {
                if token.kind == TokenKind::StringLiteral || *token.text != d.spelling {
                    continue;
                }
                let metadata = token_metadata(i);
                let group = match &metadata {
                    None => &mut unknown,
                    Some((_, rows)) if rows.iter().any(|m| matches(d, m)) => &mut visible,
                    Some(_) => &mut hidden,
                };
                group.push((i, metadata));
            }
            if let Some(indices) = requested {
                let mut selected = BTreeSet::new();
                for index in indices.split(',') {
                    let i = index.parse::<usize>()?;
                    if visible.binary_search_by_key(&i, |&(i, _)| i).is_err() {
                        return Err(format!("#{i} is not a visible token of this operator").into());
                    }
                    if !selected.insert(i) {
                        emit!("duplicate #{i}");
                    }
                }
                visible.retain(|(i, _)| selected.contains(i));
            }
            if !mode.is_empty() {
                // Order by source, but keep distinct nodes even when their spans coincide.
                let mut selections = BTreeMap::new();
                for (i, _) in visible {
                    let owners = direct_parents(i, slices);
                    if requested.is_some() && owners.is_none_or(|nodes| nodes.is_empty()) {
                        if slices {
                            return Err(format!("missing or recovered edge for #{i}").into());
                        }
                        let reason = match owners {
                            Some(_) => "no direct grammar parent",
                            None if parsed.ast.is_none() => "AST unavailable",
                            None => "parser token unavailable",
                        };
                        emit!("missing #{i} {} {reason}", location(tokens[i].span)?);
                        continue;
                    }
                    for &parent in owners.into_iter().flatten() {
                        let r = parent.range();
                        let (_, indices) = selections
                            .entry((r.start, r.end, parent.id()))
                            .or_insert_with(|| (parent, BTreeSet::new()));
                        indices.insert(i);
                    }
                }
                if requested.is_some() {
                    let mut candidates = Vec::new();
                    for (parent, indices) in selections.into_values() {
                        let r = parent.range();
                        if parent.is_recovered() {
                            if slices {
                                return Err("cannot slice a recovered parent".into());
                            }
                            for i in indices {
                                let at = location(tokens[i].span)?;
                                let node = parent.id().index();
                                emit!("recovered #{i} {at} parent={} node={node}", location(r)?);
                            }
                            continue;
                        }
                        let bytes = original(r.start, r.end)?;
                        // Disk loading strips a leading BOM and contracts CRLF inside ranges.
                        if slices
                            && (bytes.is_empty()
                                || bytes.len() != r.end - r.start
                                || text.get(r.start..r.end).is_none())
                        {
                            return Err("exact original parent bytes unavailable".into());
                        }
                        candidates.push((bytes, parent, indices));
                    }
                    // Compare overlapping pairs in source order. Equal spans can be distinct nodes.
                    let mut retained = vec![true; candidates.len()];
                    for (p, (a, _, _)) in candidates.iter().enumerate() {
                        for (k, (b, _, _)) in candidates.iter().enumerate().skip(p + 1) {
                            let nested = if a == b {
                                if slices {
                                    return Err("cannot slice equal parent spans".into());
                                }
                                emit!("same-span p{p} p{k}");
                                continue;
                            } else if b.start >= a.end {
                                break;
                            } else if b.end <= a.end {
                                k
                            } else if a.start == b.start {
                                p
                            } else {
                                if slices {
                                    return Err("cannot slice crossing parents".into());
                                }
                                emit!("crossing p{p} p{k}");
                                continue;
                            };
                            // A second container would put overlapping inner slices in one unit.
                            if slices && !retained[nested] {
                                return Err("overlapping inner slices".into());
                            }
                            retained[nested] = false;
                        }
                    }
                    if reopen.is_some_and(|k| retained.get(k) != Some(&true)) {
                        return Err("expected an outermost parent to reopen".into());
                    }
                    let mut folds = BTreeMap::new();
                    emit!("units={}", retained.iter().filter(|&&keep| keep).count());
                    for (k, (outer, parent, _)) in candidates.iter().enumerate() {
                        if !retained[k] {
                            continue;
                        }
                        let r = parent.range();
                        let at = location(r)?;
                        let kind = parent.syntax_kind();
                        let unit = &text[r.start..r.end];
                        emit!("unit p{k} {at} {kind:?} loaded={unit:?}");
                        let mut pieces = Vec::new();
                        let mut cursor = outer.start;
                        let first = candidates.partition_point(|(r, _, _)| r.start < outer.start);
                        for (p, (inner, child, indices)) in
                            candidates.iter().enumerate().skip(first)
                        {
                            if inner.start >= outer.end {
                                break;
                            }
                            if inner.end > outer.end || (inner == outer && p != k) {
                                continue;
                            }
                            if slices && p != k {
                                if cursor < inner.start {
                                    pieces.push(("outer-exclusive", k, cursor, inner.start));
                                }
                                pieces.push(("inner", p, inner.start, inner.end));
                                cursor = inner.end;
                            }
                            let from = location(child.range())?;
                            for &i in indices {
                                let TextRange { start, end } = ranges[i];
                                emit!("  #{i} {start}..{end} parent=p{p} {from} -> p{k} {at}");
                            }
                        }
                        if slices {
                            if pieces.is_empty() {
                                pieces.push(("separate", k, cursor, outer.end));
                            } else if cursor < outer.end {
                                pieces.push(("outer-exclusive", k, cursor, outer.end));
                            }
                            let mut children = Vec::new();
                            let mut joined = String::new();
                            for (role, p, start, end) in pieces {
                                if reopen.is_some() && p != k {
                                    children.push(p);
                                }
                                let part = &unit[start - outer.start..end - outer.start];
                                joined.push_str(part);
                                emit!("  {role} p{p} {start}..{end} original={part:?}");
                            }
                            if joined != unit {
                                return Err("slices do not reconstruct original parent".into());
                            }
                            if reopen.is_some() {
                                folds.insert(k, children);
                            }
                        }
                    }
                    if let Some(k) = reopen {
                        // Recover the entire disk snapshot, including gaps outside selected units.
                        let mut disk = String::with_capacity(len);
                        if let Some(map) = &source.loading_map {
                            for segment in &map.segments {
                                disk.push_str(match segment {
                                    LoadingMapSegment::Original { loaded, .. } => {
                                        &text[loaded.start..loaded.end]
                                    }
                                    LoadingMapSegment::RemovedLeadingBom { .. } => "\u{feff}",
                                    LoadingMapSegment::NormalizedNewline { .. } => "\r\n",
                                    _ => return Err("unknown disk loading segment".into()),
                                });
                            }
                        } else {
                            disk.push_str(text);
                        }
                        let render = |folded: &[usize], expand: bool| {
                            let mut preview = String::with_capacity(len);
                            let mut markers = Vec::new();
                            let mut cursor = 0;
                            for &p in folded {
                                let (bytes, parent, _) = &candidates[p];
                                preview.push_str(&disk[cursor..bytes.start]);
                                if expand {
                                    let r = parent.range();
                                    preview.push_str(&text[r.start..r.end]);
                                } else {
                                    let start = preview.len();
                                    preview.push_str(&format!("<p{p}>"));
                                    markers.push((start..preview.len(), p));
                                }
                                cursor = bytes.end;
                            }
                            preview.push_str(&disk[cursor..]);
                            (preview, markers)
                        };
                        let mut folded: Vec<_> = folds.keys().copied().collect();
                        emit!(
                            "folded={}",
                            serde_json::to_string(&render(&folded, false).0)?
                        );
                        let slot = folded.iter().position(|&p| p == k).ok_or("missing fold")?;
                        folded.splice(slot..=slot, folds[&k].iter().copied());
                        let (reopened, markers) = render(&folded, false);
                        if clicks.iter().any(|&offset| offset >= reopened.len()) {
                            return Err("click outside reopened preview".into());
                        }
                        emit!("reopened p{k}={}", serde_json::to_string(&reopened)?);
                        let (expanded, _) = render(&folded, true);
                        if expanded != disk {
                            return Err("expanded preview differs from original".into());
                        }
                        emit!("expanded={}", serde_json::to_string(&expanded)?);
                        for offset in clicks {
                            let n = markers.partition_point(|(span, _)| span.start <= offset);
                            let mut position = offset;
                            if let Some((span, p)) = markers[..n].last() {
                                let (bytes, _, indices) = &candidates[*p];
                                if offset < span.end {
                                    let inner = folds.get(p).map(Vec::as_slice).unwrap_or_default();
                                    emit!(
                                        "click {offset} marker=p{p} {}..{} tokens={indices:?} inner={inner:?}",
                                        bytes.start,
                                        bytes.end
                                    );
                                    continue;
                                }
                                // Visible bytes resume at the end of the hidden parent.
                                position = bytes.end + (offset - span.end);
                            }
                            emit!("click {offset} original={position}");
                        }
                    }
                    return Ok(());
                }
                emit!("parents={}", selections.len());
                for (parent, indices) in selections.into_values() {
                    let r = parent.range();
                    emit!(
                        "parent {} {:?} recovered={} loaded={:?}",
                        location(r)?,
                        parent.syntax_kind(),
                        parent.is_recovered(),
                        &text[r.start..r.end]
                    );
                    for i in indices {
                        let TextRange { start, end } = ranges[i];
                        emit!("  #{i} {start}..{end}");
                    }
                }
                return Ok(());
            }
            for (label, group) in [
                ("visible", visible),
                ("not-visible", hidden),
                ("unknown", unknown),
            ] {
                emit!("{label} tokens={}", group.len());
                for (i, metadata) in group {
                    explain_token(i, metadata)?;
                }
            }
        } else if let Some((a, b)) = q.split_once("..") {
            show_range(a.parse()?, b.parse()?)?;
        } else {
            return Err(format!("expected {QUERIES}").into());
        }
        Ok(())
    };
    if query == "-" {
        emit!("Enter {QUERIES} (EOF to quit)");
        for line in io::stdin().lines() {
            if let Err(error) = show(&line?) {
                if error.is::<io::Error>() {
                    return Err(error);
                }
                eprintln!("{error}");
            }
        }
    } else {
        show(&query)?;
    }
    Ok(())
}
