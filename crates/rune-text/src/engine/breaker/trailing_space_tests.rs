//! Regression tests for trailing-whitespace wrapping.
//!
//! The breaker hangs trailing spaces (Space/Tab/IdeographicSpace/OtherSpaceSeparator) on the
//! current line per the CSS "hanging trailing whitespace" rule — correct for IDE-style
//! single-line editors. `wrap_trailing_spaces()` opts out of that hang: an overflowing trailing
//! space then breaks onto the next visual line, provided a break opportunity exists (for spaces
//! that needs overflow-wrap, i.e. `wrap_anywhere()`). The gate pairs the hang with
//! `!wrap_trailing_spaces`, so these two tests pin both halves of the opt-in.

#![forbid(unsafe_code)]

use std::sync::Arc;

use crate::fonts::blob::FontBlob;
use crate::fonts::collection::FontCollection;
use crate::fonts::locale::GenericFamily;

use super::super::super::analyze::LineBreakConfig;
use super::super::super::shaped::ShapedParagraph;
use super::super::super::spans::SpanInput;
use super::super::super::{AnalysisMode, BaseDirection, EngineScratch, FamilyStack};
use super::super::{BreakParams, BrokenParagraph};

const INTER_REG: &[u8] = include_bytes!("../../../../rune-text-fonts/assets/Inter-Regular.ttf");

/// Shapes `text` with Inter at 14 pt, re-breaks it at `width`, and returns the line count.
fn line_count(text: &str, width: f32, wrap_anywhere: bool, wrap_trailing_spaces: bool) -> usize {
    let mut collection = FontCollection::new();
    collection.register_fonts(FontBlob::from_static(INTER_REG), None);
    let inter_id = collection.family_id("Inter").expect("Inter registered");
    collection.set_generic_families(GenericFamily::SansSerif, [inter_id]);
    let mut scratch = EngineScratch::new();
    let span = SpanInput::plain(FamilyStack::from_slice(&[inter_id]), 14.0);
    let shaped: Arc<ShapedParagraph> = scratch.shape_paragraph(
        text,
        &span,
        &[],
        &[],
        &[],
        BaseDirection::Ltr,
        AnalysisMode::default(),
        LineBreakConfig::default(),
        true,
        &collection,
    );
    let mut broken = BrokenParagraph::empty();
    let params = BreakParams {
        max_width: Some(width),
        wrap_anywhere,
        wrap_trailing_spaces,
        ..BreakParams::default()
    };
    scratch.rebreak_into(&mut broken, shaped, &params);
    broken.line_count()
}

#[test]
fn trailing_spaces_wrap_with_wrap_trailing_spaces() {
    // "ab" fits, then 120 spaces overflow the narrow width. With overflow-wrap active (so spaces
    // have a break opportunity) and wrap_trailing_spaces set, the overflowing spaces must wrap
    // onto further lines instead of hanging past the edge.
    let text = format!("ab{}", " ".repeat(120));
    let wrapped = line_count(&text, 24.0, true, true);
    assert!(wrapped > 1, "wrap_trailing_spaces must wrap trailing spaces onto more lines, got {wrapped}");
}

#[test]
fn trailing_spaces_hang_without_wrap_trailing_spaces() {
    // Same text, width and overflow-wrap, but the default (no wrap_trailing_spaces): trailing
    // spaces hang on the first line (IDE behaviour) and must not wrap — the gate keeps the
    // default unchanged. wrap_anywhere is held true so wrap_trailing_spaces is the only variable.
    let text = format!("ab{}", " ".repeat(120));
    let hung = line_count(&text, 24.0, true, false);
    assert_eq!(hung, 1, "without wrap_trailing_spaces trailing spaces must hang on one line, got {hung}");
}