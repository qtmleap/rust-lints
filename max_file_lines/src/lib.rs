#![feature(rustc_private)]
#![feature(default_field_values)]
#![warn(unused_extern_crates)]

extern crate rustc_ast;
extern crate rustc_errors;
extern crate rustc_span;

use rustc_ast::Crate;
use rustc_errors::{Diag, DiagCtxtHandle, Diagnostic, Level};
use rustc_lint::{EarlyContext, EarlyLintPass, LintContext};
use rustc_span::{BytePos, FileName, Span};
use serde::Deserialize;

struct MaxFileLinesDiag {
    message: String,
    help: String,
}

impl<'a> Diagnostic<'a> for MaxFileLinesDiag {
    fn into_diag(self, dcx: DiagCtxtHandle<'a>, level: Level) -> Diag<'a> {
        let mut diag = Diag::new(dcx, level, self.message);
        diag.help(self.help);
        diag
    }
}

const DEFAULT_THRESHOLD: usize = 400;

#[derive(Deserialize)]
struct Config {
    #[serde(default = "default_threshold")]
    threshold: usize,
}

const fn default_threshold() -> usize {
    DEFAULT_THRESHOLD
}

impl Default for Config {
    fn default() -> Self {
        Self { threshold: DEFAULT_THRESHOLD }
    }
}

dylint_linting::impl_early_lint! {
    /// ### What it does
    ///
    /// Warns when a local Rust source file exceeds the configured maximum line count (default 400).
    ///
    /// ### Why is this bad?
    ///
    /// Large files accumulate unrelated responsibilities and become hard to navigate and review.
    /// Split large files into cohesive submodules under domain subdirectories.
    ///
    /// ### Configuration
    ///
    /// Configure `dylint.toml` at your workspace root:
    ///
    /// ```toml
    /// [max_file_lines]
    /// threshold = 400
    /// ```
    pub MAX_FILE_LINES,
    Warn,
    "source file exceeds the configured line-count threshold",
    MaxFileLines::new()
}

struct MaxFileLines {
    config: Config,
}

impl MaxFileLines {
    fn new() -> Self {
        Self {
            config: dylint_linting::config_or_default(env!("CARGO_PKG_NAME")),
        }
    }
}

impl EarlyLintPass for MaxFileLines {
    fn check_crate(&mut self, cx: &EarlyContext<'_>, _krate: &Crate) {
        let sm = cx.sess().source_map();
        let threshold = self.config.threshold;
        for file in sm.files().iter() {
            if file.is_imported() {
                continue;
            }
            let FileName::Real(real) = &file.name else {
                continue;
            };
            let Some(local_path) = real.local_path() else {
                continue;
            };
            if local_path.extension().and_then(|e| e.to_str()) != Some("rs") {
                continue;
            }
            let lines = file.count_lines();
            if lines > threshold {
                let start = file.start_pos;
                let end = file.end_position();
                let first_line_end = file.line_bounds(0).end;
                let trimmed_end = first_line_end.0.saturating_sub(1).max(start.0).min(end.0);
                let span = Span::with_root_ctxt(start, BytePos(trimmed_end));
                cx.emit_span_lint(
                    MAX_FILE_LINES,
                    span,
                    MaxFileLinesDiag {
                        message: format!(
                            "file `{}` has {} lines (limit: {})",
                            local_path.display(),
                            lines,
                            threshold,
                        ),
                        help: "consider splitting this file into smaller domain submodules".to_owned(),
                    },
                );
            }
        }
    }
}
