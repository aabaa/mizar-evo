//! Run `cargo run --frozen -p mizar-resolve --example algorithm_calls -- ROOT [BYTE | --at BYTE... | --adjacent BYTE... | --compare BYTE BYTE | --select START..END... | --swap START..END I J [--cursor BYTE... | --select START..END | --original START..END | --enclose START..END... | --copy START..END... | (--budget K[,K...] | --excess B[,B...] | --max-bytes N[,N...]) START..END... [--forbid START..END...]...]]`.
//! Use a locked workspace with one dependency-free member and one .miz file.
//! Omit BYTE to list callers, or give a zero-based original UTF-8 byte offset
//! inside one declaration. Use ROOT --at BYTE... to find all enclosing calls
//! per offset, with one-based actuals in written order. Ranges are half-open.
//! A degraded application or selected part yields only a candidate.
//! Use --adjacent to select the previous and next actuals from each byte
//! independently. A callee leads to the first actual. Only unambiguous Exact
//! ranges yield selections. Text between selections is quoted from the original.
//! Use --compare for two distinct actuals of one unambiguous Exact application.
//! It lists the inclusive argument interval in API order and links each selected
//! byte to the written callee, without matching actuals to formal parameters.
//! Use --select for nonempty original ranges. In a single Exact application,
//! quote the complete run of touched actuals, marking cuts and extra outer text.
//! A selection wholly in a gap touches neither neighbor.
//! Use --swap with the full application range and two one-based actual numbers.
//! Preview offsets count UTF-8 bytes from the start of the unescaped preview.
//! Append --cursor to trace preview bytes to absolute original bytes and back.
//! Only character boundaries strictly inside an actual or retained gap qualify.
//! Append --select START..END instead to trace one nonempty preview range.
//! Concatenate original slices in preview order. With --original START..END,
//! trace a nonempty absolute original range within the application instead.
//! Read the numbered preview fragments in the reported original order.
//! Use --enclose START..END... to also show the smallest continuous preview
//! covering each original selection. Numbered fragments are in display order.
//! Extra rows identify unselected source inside the span. Equal bytes can
//! still come from reordered fragments. Range endpoints may lie on seams.
//! Use --copy START..END... for the fewest preview intervals containing only
//! the selected original bytes. Copy intervals in display order. To restore
//! the original text, read the individual fragments in original read order.
//! Use --budget K[,K...] START..END... to also list every way to cover those
//! intervals with the fewest extra bytes in at most K copies (positive K).
//! Use --excess B[,B...] START..END... for the fewest copies with at most
//! B extra bytes (zero allowed), then the fewest extra bytes. All ties are
//! listed. Look up each included preview gap in the source rows below.
//! Use --max-bytes N[,N...] START..END... for the fewest copies of at most
//! N bytes each (positive N), then the fewest extra bytes. For each tied
//! set of included gaps, split longest first at UTF-8 character boundaries.
//! Append --forbid START..END... to exclude nonempty preview ranges together.
//! Repeat --forbid to compare independent sets. A forbidden required byte
//! rules out the selection. A forbidden gap forces a separate copy across it.
//! This only displays text, without editing, reparsing or checking meaning.
//! Unresolved sites imply no target, recursion, executability or contract result.

use mizar_resolve::{
    env::SymbolKind, imports::LockedWorkspace, resolved_ast::ModuleId,
    symbols::source_algorithm_call_navigation,
};
use mizar_session::{
    DiskSourceLoader, InMemorySessionIdAllocator, LoadedToOriginalRange, LoadedToOriginalRangeKind,
    ModulePath, SessionIdAllocator, SnapshotRegistry, SourceAnchor, SourceInput, SourceOriginInput,
    TextRange, ToolchainInfo, WorkspaceRoot, hash_text, normalize_source_path,
};
use std::{env, error::Error, fs, path::Path};

fn span(range: &LoadedToOriginalRange) -> String {
    let TextRange { start, end } = range.original;
    format!("{start}..{end} ({:?})", range.kind)
}

fn parse_range(range: &str) -> Result<(usize, usize), Box<dyn Error>> {
    let (start, end) = range.split_once("..").ok_or("expected START..END")?;
    Ok((start.parse()?, end.parse()?))
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let adjacent = args.get(1).is_some_and(|flag| flag == "--adjacent");
    let mut selections = Vec::new();
    let mut swap = None;
    let mut swap_selections = Vec::new();
    let mut enclose = false;
    let mut copy_segments = false;
    let mut budgets = Vec::new();
    let mut excess_budget = false;
    let mut max_bytes = false;
    let mut forbidden_sets = Vec::new();
    let (root, byte, positions, comparison) = match args.as_slice() {
        [root] => (root, None, vec![], None),
        [root, byte]
            if !adjacent
                && !matches!(byte.as_str(), "--at" | "--compare" | "--select" | "--swap") =>
        {
            (root, Some(byte.parse::<usize>()?), vec![], None)
        }
        [root, flag, range, i, j, rest @ ..] if flag == "--swap" => {
            let cursors: &[String] = match rest {
                [] => rest,
                [option, bytes @ ..] if option == "--cursor" && !bytes.is_empty() => bytes,
                [option, selection] if matches!(option.as_str(), "--select" | "--original") => {
                    swap_selections.push((option == "--original", parse_range(selection)?));
                    &[]
                }
                [option, ranges @ ..]
                    if matches!(
                        option.as_str(),
                        "--enclose" | "--copy" | "--budget" | "--excess" | "--max-bytes"
                    ) && !ranges.is_empty() =>
                {
                    enclose = option == "--enclose";
                    copy_segments = !enclose;
                    excess_budget = option == "--excess";
                    max_bytes = option == "--max-bytes";
                    let ranges = if option == "--budget" || excess_budget || max_bytes {
                        if ranges.len() < 2 {
                            return Err(if max_bytes {
                                "expected --max-bytes N[,N...] START..END...".into()
                            } else if excess_budget {
                                "expected --excess B[,B...] START..END...".into()
                            } else {
                                "expected --budget K[,K...] START..END...".into()
                            });
                        }
                        for limit in ranges[0].split(',') {
                            budgets.push(if excess_budget {
                                limit.parse::<usize>()?
                            } else {
                                limit.parse::<std::num::NonZeroUsize>()?.get()
                            });
                        }
                        &ranges[1..]
                    } else {
                        ranges
                    };
                    for range in ranges {
                        if !budgets.is_empty() && range == "--forbid" {
                            forbidden_sets.push(Vec::new());
                        } else if let Some(set) = forbidden_sets.last_mut() {
                            let (start, end) = parse_range(range)?;
                            set.push(start..end);
                        } else {
                            swap_selections.push((true, parse_range(range)?));
                        }
                    }
                    if swap_selections.is_empty() || forbidden_sets.iter().any(Vec::is_empty) {
                        return Err(
                            "expected original ranges before --forbid and preview ranges after it"
                                .into(),
                        );
                    }
                    &[]
                }
                _ => {
                    return Err(
                        "expected --cursor BYTE..., --select START..END, --original START..END, --enclose START..END..., --copy START..END... or (--budget K[,K...] | --excess B[,B...] | --max-bytes N[,N...]) START..END... [--forbid START..END...]... after swap numbers"
                            .into(),
                    );
                }
            };
            selections.push(parse_range(range)?);
            swap = Some((i.parse::<usize>()?, j.parse::<usize>()?, cursors));
            (root, None, vec![], None)
        }
        [root, flag, ranges @ ..] if flag == "--select" && !ranges.is_empty() => {
            for range in ranges {
                selections.push(parse_range(range)?);
            }
            (root, None, vec![], None)
        }
        [root, flag, left, right] if flag == "--compare" => (
            root,
            None,
            vec![],
            Some((left.parse::<usize>()?, right.parse::<usize>()?)),
        ),
        [root, flag, bytes @ ..] if (adjacent || flag == "--at") && !bytes.is_empty() => (
            root,
            None,
            bytes
                .iter()
                .map(|b| b.parse::<usize>())
                .collect::<Result<Vec<_>, _>>()?,
            None,
        ),
        _ => {
            return Err(
                "usage: algorithm_calls ROOT [BYTE | --at BYTE... | --adjacent BYTE... | --compare BYTE BYTE | --select START..END... | --swap START..END I J [--cursor BYTE... | --select START..END | --original START..END | --enclose START..END... | --copy START..END... | (--budget K[,K...] | --excess B[,B...] | --max-bytes N[,N...]) START..END... [--forbid START..END...]...]]".into(),
            );
        }
    };
    let workspace = WorkspaceRoot::new(root);
    let locked = LockedWorkspace::read(&workspace, None)?;
    let mut members = locked.members();
    let (Some((key, package, inputs)), None) = (members.next(), members.next()) else {
        return Err("expected one workspace member".into());
    };
    let [file] = package.files.as_slice() else {
        return Err("expected one .miz source".into());
    };
    let path = package.root.join(&file.normalized_path);
    let module = file
        .source_relative_path
        .strip_suffix(".miz")
        .ok_or("invalid module")?;
    let input = SourceInput {
        package_id: package.package_id.clone(),
        module_path: ModulePath::new(module.replace('/', ".")),
        normalized_path: normalize_source_path(&package.root, &path)?,
        edition: package.edition.clone(),
        origin: SourceOriginInput::Disk { path: path.clone() },
    };
    let entry = ModuleId::new(input.package_id.clone(), input.module_path.clone());
    let ids = InMemorySessionIdAllocator::new();
    let registry = SnapshotRegistry::new();
    let (snapshot, _lease, sources) = registry.load_snapshot(
        ids.next_request_id()?,
        (
            workspace,
            vec![],
            hash_text(&fs::read_to_string(Path::new(root).join("Cargo.lock"))?),
            ToolchainInfo::new(env!("CARGO_PKG_VERSION")),
            inputs,
        ),
        vec![(DiskSourceLoader::new(&package.root), input)],
    )?;
    let graph = locked.load_local(key, &entry, sources[0].0.source_hash, snapshot.id, &ids)?;
    let (arena, symbols) = graph.source(&entry).ok_or("missing local source")?;
    let source = arena.source_context().ok_or("missing source context")?;
    let calls = source_algorithm_call_navigation(arena, symbols)?;
    let original = graph
        .source_comments(&entry)
        .map_or(source.source_text.as_ref(), |witness| {
            witness.original_text()
        });
    if fs::read(&path)? != original.as_bytes() {
        return Err("source changed during inspection".into());
    }
    if !selections.is_empty() {
        println!("{} (original UTF-8 bytes, end exclusive)", path.display());
        for (start, end) in selections {
            if start >= end {
                return Err("expected a nonempty selection".into());
            }
            let selected = original.get(start..end).ok_or("invalid original range")?;
            println!("selection {start}..{end} {selected:?}");
            let mut enclosing = calls
                .iter()
                .filter(|(_, _, app, ..)| app.original.start <= start && end <= app.original.end);
            let (Some((caller, region, application, callee, actuals, state)), None) =
                (enclosing.next(), enclosing.next())
            else {
                println!("  Unresolved: expected exactly one enclosing application");
                continue;
            };
            println!(
                "  {} {region:?} {state:?} application {}",
                caller.primary_spelling(),
                span(application)
            );
            if actuals
                .iter()
                .chain([application, callee])
                .any(|part| part.kind != LoadedToOriginalRangeKind::Exact)
            {
                println!("  cannot select degraded ranges");
                continue;
            }
            if let Some((i, j, cursors)) = swap {
                if application.original != (TextRange { start, end }) {
                    return Err("expected the full application range".into());
                }
                if i == j || i.min(j) == 0 || i.max(j) > actuals.len() {
                    return Err("expected two distinct one-based actual numbers in range".into());
                }
                let mut previous = start;
                for part in std::iter::once(callee).chain(actuals) {
                    let range = part.original;
                    if range.start < previous
                        || range.start >= range.end
                        || range.end > end
                        || original.get(range.start..range.end).is_none()
                    {
                        return Err("expected disjoint valid ranges in API order".into());
                    }
                    previous = range.end;
                }

                // Only permute the sources. Each gap still ends at its original slot.
                let mut sources = actuals.iter().enumerate().collect::<Vec<_>>();
                sources.swap(i - 1, j - 1);
                let mut preview = String::with_capacity(selected.len());
                let mut pieces = Vec::new();
                let mut append = |preview: &mut String, range: std::ops::Range<usize>, actual| {
                    let offset = preview.len();
                    preview.push_str(&original[range.clone()]);
                    if !cursors.is_empty() || !swap_selections.is_empty() {
                        pieces.push((offset..preview.len(), range, actual));
                    }
                    offset
                };
                let mut cursor = callee.original.end;
                if !swap_selections.is_empty() {
                    append(&mut preview, start..cursor, None);
                } else {
                    preview.push_str(&original[start..cursor]);
                }
                for (slot, (from, arg)) in sources.into_iter().enumerate() {
                    let dest = actuals[slot].original;
                    append(&mut preview, cursor..dest.start, None);
                    let offset = append(
                        &mut preview,
                        arg.original.start..arg.original.end,
                        Some(from + 1),
                    );
                    println!(
                        "  actual {} preview {offset}..{} -> original actual {} {}",
                        slot + 1,
                        preview.len(),
                        from + 1,
                        span(arg)
                    );
                    cursor = dest.end;
                }
                append(&mut preview, cursor..end, None);
                println!("  preview {preview:?}");
                for range in forbidden_sets.iter().flatten() {
                    if range.is_empty() || preview.get(range.clone()).is_none() {
                        return Err(
                            "expected a nonempty forbidden UTF-8 range within the preview".into(),
                        );
                    }
                }
                if forbidden_sets.is_empty() {
                    forbidden_sets.push(Vec::new());
                }
                for (&(from_original, (left, right)), forbidden) in swap_selections
                    .iter()
                    .flat_map(|selection| forbidden_sets.iter().map(move |set| (selection, set)))
                {
                    let (input_name, input_text, output_name, output_text) = if from_original {
                        if left < start || right > end {
                            return Err(
                                "expected a selection within the original application".into()
                            );
                        }
                        ("original", original, "preview", preview.as_str())
                    } else {
                        ("preview", preview.as_str(), "original", original)
                    };
                    let selection = input_text
                        .get(left..right)
                        .filter(|s| !s.is_empty())
                        .ok_or_else(|| {
                            format!("expected a nonempty UTF-8 range within the {input_name}")
                        })?;
                    let mut fragments = Vec::new();
                    let mut conflicts = Vec::new();
                    let mut segments: Vec<std::ops::Range<usize>> = Vec::new();
                    let mut cover = preview.len()..0;
                    for (dest, source, actual) in &pieces {
                        let (input, output) = if from_original {
                            (source, dest)
                        } else {
                            (dest, source)
                        };
                        let lo = left.max(input.start);
                        let hi = right.min(input.end);
                        if lo >= hi {
                            continue;
                        }
                        let from = output.start + (lo - input.start);
                        let to = output.start + (hi - input.start);
                        let text = output_text
                            .get(from..to)
                            .ok_or_else(|| format!("invalid {output_name} fragment"))?;
                        let role = match actual {
                            Some(number) => format!("actual {number}"),
                            None if source.end == callee.original.end => "prefix".to_owned(),
                            None => "gap".to_owned(),
                        };
                        let line = if from_original {
                            for range in forbidden {
                                let a = from.max(range.start);
                                let b = to.min(range.end);
                                if a < b {
                                    let first = lo + (a - from);
                                    let last = lo + (b - from);
                                    conflicts.push(format!(
                                        "    forbidden preview {a}..{b} <- original {role} {first}..{last} {:?}",
                                        &original[first..last]
                                    ));
                                }
                            }
                            if copy_segments {
                                // Every break in display order skips unselected bytes.
                                match segments.last_mut() {
                                    Some(last) if last.end == from => last.end = to,
                                    _ => segments.push(from..to),
                                }
                            }
                            cover.start = cover.start.min(from);
                            cover.end = to;
                            let number = fragments.len() + 1;
                            format!(
                                "    #{number} preview {from}..{to} <- original {role} {lo}..{hi} {text:?}"
                            )
                        } else {
                            format!(
                                "    preview {lo}..{hi} -> original {role} {from}..{to} {text:?}"
                            )
                        };
                        fragments.push((lo, text, line));
                    }
                    // Pieces are emitted in preview order, even for equal spellings.
                    let mut order = (1..=fragments.len()).collect::<Vec<_>>();
                    if from_original {
                        order.sort_unstable_by_key(|&n| fragments[n - 1].0);
                    }
                    let restored = order
                        .iter()
                        .map(|&n| fragments[n - 1].1)
                        .collect::<String>();
                    if restored != selection {
                        return Err(format!(
                            "{output_name} fragments do not reconstruct {input_name} selection"
                        )
                        .into());
                    }
                    println!("  {input_name} selection {left}..{right} {selection:?}");
                    if !forbidden.is_empty() {
                        println!("  forbidden preview ranges {forbidden:?}");
                    }
                    if !conflicts.is_empty() {
                        println!("  copy refused: forbidden bytes required by selection");
                        for conflict in conflicts {
                            println!("{conflict}");
                        }
                        continue;
                    }
                    for (_, _, line) in fragments {
                        println!("{line}");
                    }
                    if from_original {
                        println!("  original read order {order:?}");
                    }
                    println!("  {output_name} bytes in {input_name} order {restored:?}");
                    if copy_segments {
                        let (heading, label) = if max_bytes {
                            ("required intervals before splitting", "required")
                        } else {
                            ("minimum copy intervals in display order", "copy")
                        };
                        println!("  {heading}: {}", segments.len());
                        let mut display = String::with_capacity(selection.len());
                        for segment in &segments {
                            let text = &preview[segment.clone()];
                            println!("    {label} preview {segment:?} {text:?}");
                            display.push_str(text);
                        }
                        println!("  preview bytes in display order {display:?}");
                        let gaps = segments.windows(2).map(|w| w[0].end..w[1].start);
                        let cuts = gaps
                            .clone()
                            .filter(|gap| {
                                forbidden
                                    .iter()
                                    .any(|r| r.start < gap.end && gap.start < r.end)
                            })
                            .collect::<Vec<_>>();
                        let minimum = cuts.len() + 1;
                        if !cuts.is_empty() {
                            if max_bytes {
                                println!("  mandatory cuts at {cuts:?}");
                            } else {
                                println!("  mandatory cuts at {cuts:?}, minimum copies {minimum}");
                            }
                        }
                        for &limit in &budgets {
                            if max_bytes {
                                // An optimum can trim every partial gap. One swap leaves
                                // at most two gaps, so try every legal set of bridges.
                                let mut plans = Vec::new();
                                'plan: for mask in 0..1usize << gaps.len() {
                                    let mut portions = segments.clone();
                                    let mut included = Vec::new();
                                    for (i, gap) in gaps.clone().enumerate().rev() {
                                        if mask & (1 << i) != 0 {
                                            if cuts.contains(&gap) || gap.len() >= limit {
                                                continue 'plan;
                                            }
                                            portions[i].end = portions.remove(i + 1).end;
                                            included.push(gap);
                                        }
                                    }
                                    // The longest legal prefix reaches at least as far
                                    // as any other split after the same number of copies.
                                    let mut ranges = Vec::new();
                                    for part in portions {
                                        let mut start = part.start;
                                        while start < part.end {
                                            let end = preview.floor_char_boundary(
                                                start + limit.min(part.end - start),
                                            );
                                            if end == start {
                                                continue 'plan;
                                            }
                                            ranges.push(start..end);
                                            start = end;
                                        }
                                    }
                                    included.reverse();
                                    let extra = included.iter().map(|gap| gap.len()).sum::<usize>();
                                    plans.push(((ranges.len(), extra), ranges, included));
                                }
                                let Some(best) = plans.iter().map(|p| p.0).min() else {
                                    println!(
                                        "  max bytes {limit}: infeasible, required UTF-8 character exceeds limit"
                                    );
                                    continue;
                                };
                                for (cost, ranges, included) in plans {
                                    if cost == best {
                                        let text = ranges
                                            .iter()
                                            .map(|r| &preview[r.clone()])
                                            .collect::<String>();
                                        let (k, extra) = cost;
                                        println!(
                                            "  max bytes {limit}: minimum copies {k}, {ranges:?}, extra bytes {extra}, included gaps {included:?}, {text:?}"
                                        );
                                    }
                                }
                                continue;
                            }
                            // If the whole cover is unavailable, we can save at most
                            // one copy by bridging a single affordable gap.
                            let k = if !excess_budget {
                                limit
                            } else if cuts.is_empty() && cover.len() - selection.len() <= limit {
                                1
                            } else if gaps
                                .clone()
                                .any(|gap| !cuts.contains(&gap) && gap.len() <= limit)
                            {
                                segments.len() - 1
                            } else {
                                segments.len()
                            };
                            if k < minimum {
                                println!("  copy budget {k}: infeasible, minimum copies {minimum}");
                                continue;
                            }
                            let choices = if k >= segments.len() {
                                vec![segments.clone()]
                            } else if k == 1 {
                                vec![vec![cover.clone()]]
                            } else {
                                // With two copies we must skip the mandatory gap
                                // if present. Otherwise skip any widest gap.
                                let eligible = gaps
                                    .clone()
                                    .filter(|gap| cuts.is_empty() || cuts.contains(gap));
                                let widest = eligible.clone().map(|gap| gap.len()).max();
                                eligible
                                    .filter(|gap| Some(gap.len()) == widest)
                                    .map(|gap| vec![cover.start..gap.start, gap.end..cover.end])
                                    .collect()
                            };
                            for ranges in choices {
                                let text = ranges
                                    .iter()
                                    .map(|r| &preview[r.clone()])
                                    .collect::<String>();
                                let extra = text.len() - selection.len();
                                if excess_budget {
                                    let included = gaps
                                        .clone()
                                        .filter(|gap| ranges.iter().any(|r| r.contains(&gap.start)))
                                        .collect::<Vec<_>>();
                                    println!(
                                        "  excess budget {limit}: minimum copies {k}, {ranges:?}, extra bytes {extra}, included gaps {included:?}, {text:?}"
                                    );
                                } else {
                                    println!(
                                        "  copy budget {k}: {ranges:?}, extra bytes {extra}, {text:?}"
                                    );
                                }
                            }
                        }
                    }
                    if enclose {
                        let copy = &preview[cover.clone()];
                        let extra = copy.len() - selection.len();
                        let status = if extra != 0 {
                            "includes extra source"
                        } else if order.is_sorted() {
                            "exact in original order"
                        } else {
                            "reordered without extra source"
                        };
                        println!("  minimum preview {cover:?} {copy:?}");
                        println!(
                            "  continuous copy {status}, {extra} extra bytes, bytes match original = {}",
                            copy == selection
                        );
                        if extra == 0 {
                            continue;
                        }
                    }
                    if enclose || (!budgets.is_empty() && segments.len() > 1) {
                        if !enclose {
                            println!("  gaps between required copy intervals:");
                        }
                        // Clip each copied piece to the cover, then subtract the selection.
                        for (dest, source, actual) in &pieces {
                            let from = dest.start.max(cover.start);
                            let to = dest.end.min(cover.end);
                            if from >= to {
                                continue;
                            }
                            let lo = source.start + (from - dest.start);
                            let hi = source.start + (to - dest.start);
                            for (first, last) in [(lo, hi.min(left)), (lo.max(right), hi)] {
                                if first >= last {
                                    continue;
                                }
                                let offset = from + (first - lo);
                                let limit = from + (last - lo);
                                let role = match actual {
                                    Some(n) => format!("actual {n}"),
                                    None => "gap".to_owned(),
                                };
                                println!(
                                    "    extra preview {offset}..{limit} <- original {role} {first}..{last} {:?}",
                                    &original[first..last]
                                );
                            }
                        }
                    }
                }
                for position in cursors {
                    let byte = position.parse::<usize>()?;
                    let Some((dest, source, actual)) = pieces.iter().find(|(dest, ..)| {
                        dest.start < byte && byte < dest.end && preview.is_char_boundary(byte)
                    }) else {
                        println!(
                            "  preview relative byte {byte}: expected an interior UTF-8 position in an actual or gap"
                        );
                        continue;
                    };
                    let absolute = source.start + (byte - dest.start);
                    let (back, origin, _) = pieces
                        .iter()
                        .find(|(_, range, _)| range.start < absolute && absolute < range.end)
                        .ok_or("missing original cursor position")?;
                    let relative = back.start + (absolute - origin.start);
                    if relative != byte || !original.is_char_boundary(absolute) {
                        return Err("invalid cursor roundtrip".into());
                    }
                    let role = match actual {
                        Some(number) => format!("actual {number}"),
                        None => format!("gap {}..{}", source.start, source.end),
                    };
                    println!(
                        "  preview relative byte {byte} -> original {role} absolute byte {absolute} \
                         -> preview relative byte {relative}"
                    );
                }
                continue;
            }
            let mut touched = actuals
                .iter()
                .enumerate()
                .filter(|(_, arg)| arg.original.start < end && start < arg.original.end);
            let Some((first, head)) = touched.next() else {
                println!("  no actual touched");
                continue;
            };
            let (last, tail) = touched.next_back().unwrap_or((first, head));
            let from = head.original.start;
            let to = tail.original.end;
            let text = original.get(from..to).ok_or("invalid argument range")?;
            println!("  extract {from}..{to} {text:?}");
            for (offset, arg) in actuals[first..=last].iter().enumerate() {
                print!("  actual {} {}", first + offset + 1, span(arg));
                if arg.original.start < start {
                    print!(" cut start at {start}");
                }
                if end < arg.original.end {
                    print!(" cut end at {end}");
                }
                println!();
            }
            for (left, right) in [(start, from), (to, end)] {
                if left < right {
                    let extra = original.get(left..right).ok_or("invalid outer range")?;
                    println!("  extra {left}..{right} {extra:?}");
                }
            }
        }
        return Ok(());
    }
    if let Some((left, right)) = comparison {
        let select = |position| {
            let contains = |range: &LoadedToOriginalRange| {
                (range.original.start..range.original.end).contains(&position)
            };
            // Count all enclosing applications before checking precision or role.
            let mut enclosing = calls.iter().filter(|(_, _, app, ..)| contains(app));
            let (Some(call), None) = (enclosing.next(), enclosing.next()) else {
                return Err("expected exactly one enclosing application per byte");
            };
            let (.., args, _) = call;
            let mut actuals = args.iter().enumerate().filter(|(_, arg)| contains(arg));
            let (Some((index, _)), None) = (actuals.next(), actuals.next()) else {
                return Err("expected exactly one actual argument per byte");
            };
            Ok((call, index))
        };
        let (call, a) = select(left)?;
        let (other, b) = select(right)?;
        if !std::ptr::eq(call, other) || a == b {
            return Err("expected distinct actual arguments of the same application".into());
        }
        let (caller, region, application, callee, args, state) = call;
        if application.kind != LoadedToOriginalRangeKind::Exact
            || callee.kind != LoadedToOriginalRangeKind::Exact
            || args
                .iter()
                .any(|arg| arg.kind != LoadedToOriginalRangeKind::Exact)
        {
            return Err("cannot compare degraded ranges".into());
        }
        println!("{} (original UTF-8 bytes, end exclusive)", path.display());
        println!(
            "{} {region:?} {state:?} application {}",
            caller.primary_spelling(),
            span(application)
        );
        let first = a.min(b);
        for (offset, arg) in args[first..=a.max(b)].iter().enumerate() {
            let i = first + offset;
            print!("  actual {} {}", i + 1, span(arg));
            if i == a || i == b {
                print!(
                    " byte {} -> callee {}",
                    if i == a { left } else { right },
                    span(callee)
                );
            }
            println!();
        }
        return Ok(());
    }
    if !positions.is_empty() {
        println!("{} (original UTF-8 bytes, end exclusive)", path.display());
        for position in positions {
            println!("byte {position}");
            let contains = |range: &LoadedToOriginalRange| {
                (range.original.start..range.original.end).contains(&position)
            };
            if adjacent {
                let mut enclosing = calls.iter().filter(|(_, _, app, ..)| contains(app));
                let (Some((caller, region, application, callee, actuals, state)), None) =
                    (enclosing.next(), enclosing.next())
                else {
                    println!("  Unresolved: expected exactly one enclosing application");
                    continue;
                };
                println!(
                    "  {} {region:?} {state:?} application {}",
                    caller.primary_spelling(),
                    span(application)
                );
                // Slot zero is the callee. Actuals keep their one-based API order.
                let parts = std::iter::once(callee).chain(actuals);
                let mut hits = parts.clone().enumerate().filter(|(_, part)| contains(part));
                let (Some((slot, current)), None) = (hits.next(), hits.next()) else {
                    println!("  expected exactly one callee or actual");
                    continue;
                };
                if parts
                    .chain([application])
                    .any(|part| part.kind != LoadedToOriginalRangeKind::Exact)
                {
                    println!("  cannot navigate degraded ranges");
                    continue;
                }
                if slot == 0 {
                    println!("  callee {}", span(current));
                } else {
                    println!("  actual {slot} {}", span(current));
                }
                for (direction, index) in [("previous", slot.checked_sub(2)), ("next", Some(slot))]
                {
                    let Some(i) = index.filter(|&i| i < actuals.len()) else {
                        println!("  {direction} none");
                        continue;
                    };
                    let neighbor = &actuals[i];
                    let (left, right) = if i < slot {
                        (neighbor, current)
                    } else {
                        (current, neighbor)
                    };
                    let start = left.original.end;
                    let end = right.original.start;
                    let between = original.get(start..end).ok_or("invalid argument gap")?;
                    println!(
                        "  {direction} actual {} {} between {start}..{end} {between:?}",
                        i + 1,
                        span(neighbor)
                    );
                }
                continue;
            }
            for (caller, region, application, callee, args, state) in &calls {
                if !contains(application) {
                    continue;
                }
                let (role, precision) = if contains(callee) {
                    (format!("callee {}", span(callee)), callee.kind)
                } else if let Some(i) = args.iter().position(contains) {
                    (format!("actual {} {}", i + 1, span(&args[i])), args[i].kind)
                } else {
                    ("other".to_owned(), application.kind)
                };
                let confidence = if application.kind == LoadedToOriginalRangeKind::Exact
                    && precision == LoadedToOriginalRangeKind::Exact
                {
                    "match"
                } else {
                    "candidate"
                };
                println!(
                    "  {confidence} {} {region:?} {state:?} application {} {role}",
                    caller.primary_spelling(),
                    span(application)
                );
            }
        }
        return Ok(());
    }
    let mut callers = Vec::new();
    for caller in symbols
        .symbols()
        .iter()
        .filter(|s| s.kind() == SymbolKind::Algorithm)
    {
        let SourceAnchor::Range(range) = caller.origin().anchor() else {
            return Err("missing declaration range".into());
        };
        let loaded = TextRange {
            start: range.start,
            end: range.end,
        };
        let declaration = match &source.loading_map {
            Some(map) => map
                .original_range_for_loaded(range.source_id, loaded)
                .map_err(|error| format!("{error:?}"))?,
            None => LoadedToOriginalRange {
                original: loaded,
                kind: LoadedToOriginalRangeKind::Exact,
            },
        };
        let TextRange { start, end } = declaration.original;
        if byte.is_none_or(|position| (start..end).contains(&position)) {
            callers.push((caller, declaration));
        }
    }
    if byte.is_some() && callers.len() != 1 {
        return Err("expected a byte inside exactly one local algorithm declaration".into());
    }
    callers.sort_by_key(|(_, declaration)| declaration.original.start);
    println!("{} (original UTF-8 bytes, end exclusive)", path.display());
    for (caller, declaration) in callers {
        println!(
            "algorithm {} {}",
            caller.primary_spelling(),
            span(&declaration)
        );
        for (_, region, application, callee, args, state) in calls
            .iter()
            .filter(|(owner, ..)| std::ptr::eq(*owner, caller))
        {
            println!(
                "  {region:?} {state:?} application {} callee {} arguments [{}]",
                span(application),
                span(callee),
                args.iter().map(span).collect::<Vec<_>>().join(", ")
            );
        }
    }
    Ok(())
}
