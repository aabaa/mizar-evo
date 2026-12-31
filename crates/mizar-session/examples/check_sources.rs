//! Read local UTF-8 files in argument order, including paths after a failure.
//! From the repository root, run
//! ```text
//! cargo run -p mizar-session --example check_sources -- \
//!     examples/narrow-import/src/intro.miz examples/narrow-import/src/workshop.miz
//! ```
//! Session normalization removes a leading BOM and converts CRLF to LF.
//! A nonempty original file must end in LF, even if it contains only a BOM.
//!
//! This example reports every path and succeeds only if all are unchanged.
//! It skips workspace selection and never edits files. `cargo mizar fmt --check`
//! still reports the first formatting problem in its selection.

use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::{env, fs};

fn main() -> io::Result<ExitCode> {
    let mut paths = env::args_os().skip(1).map(PathBuf::from).peekable();
    if paths.peek().is_none() {
        eprintln!("usage: check_sources FILE.miz [FILE.miz ...]");
        return Ok(ExitCode::FAILURE);
    }
    let files = paths.map(|path| {
        let text = fs::read_to_string(&path);
        (path, text)
    });
    report(files, io::stdout().lock())
}

fn report(
    files: impl IntoIterator<Item = (PathBuf, io::Result<String>)>,
    mut out: impl Write,
) -> io::Result<ExitCode> {
    let mut status = ExitCode::SUCCESS;
    for (path, result) in files {
        let text = match result {
            Ok(text) => text,
            Err(error) => {
                writeln!(out, "{path:?}: read failure ({error})")?;
                status = ExitCode::FAILURE;
                continue;
            }
        };
        let normalize = mizar_session::normalize_source_text(&text).1.is_some();
        let missing_lf = !text.is_empty() && !text.ends_with('\n');
        let reason = match (normalize, missing_lf) {
            (false, false) => "unchanged",
            (true, false) => "Session normalization",
            (false, true) => "missing final LF",
            (true, true) => "Session normalization and missing final LF",
        };
        writeln!(out, "{path:?}: {reason}")?;
        if normalize || missing_lf {
            status = ExitCode::FAILURE;
        }
    }
    Ok(status)
}

#[test]
fn reports_each_input_in_order_after_formatting_and_read_failures() {
    let files = [
        ("crlf.miz".into(), Ok(":: a\r\n".into())),
        ("missing.miz".into(), Err(io::Error::other("unavailable"))),
        ("unterminated.miz".into(), Ok(":: b".into())),
        ("bom.miz".into(), Ok("\u{feff}".into())),
        ("empty.miz".into(), Ok(String::new())),
        ("clean.miz".into(), Ok(":: c\r :: d  \n".into())),
    ];
    let mut out = Vec::new();
    assert_eq!(report(files, &mut out).unwrap(), ExitCode::FAILURE);
    assert_eq!(
        String::from_utf8(out).unwrap(),
        r#""crlf.miz": Session normalization
"missing.miz": read failure (unavailable)
"unterminated.miz": missing final LF
"bom.miz": Session normalization and missing final LF
"empty.miz": unchanged
"clean.miz": unchanged
"#
    );
    let clean = [("ok.miz".into(), Ok(":: ok\n".into()))];
    assert_eq!(report(clean, io::sink()).unwrap(), ExitCode::SUCCESS);
}
