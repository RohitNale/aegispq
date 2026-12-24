//! Shared layout helpers for AegisPQ screens.

pub mod icons;

use gpui::prelude::*;
use gpui::{ClickEvent, Div, FontWeight, SharedString, Stateful, div};

use aegispq_crypto_ssh::audit::RiskClass;

use crate::theme::{self, *};
pub use crate::theme::{px, set_zoom_percent};

/// Break a long unbroken string into fixed-width display lines.
pub fn chunked(text: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let mut out = Vec::new();
    for line in text.lines() {
        if line.is_empty() {
            out.push(String::new());
            continue;
        }
        let chars: Vec<char> = line.chars().collect();
        for piece in chars.chunks(width) {
            out.push(piece.iter().collect());
        }
    }
    out
}

/// Monospace block where each entry is its own line. Avoids relying on text
/// wrapping for long base64 key material.
pub fn mono_block(lines: &[String], size: f32, color: u32) -> Div {
    let mut col = div().flex().flex_col().w_full();
    for line in lines {
        col = col.child(
            div()
                .font_family(FONT_MONO)
                .text_size(px(size))
                .line_height(px(size * 1.55))
                .text_color(c(color))
                .whitespace_nowrap()
                .child(line.clone()),
        );
    }
    col
}

pub fn page_header(title: &'static str, subtitle: &'static str, right: impl IntoElement) -> Div {
    div()
        .flex()
        .flex_row()
        .items_start()
        .justify_between()
        .gap(px(20.))
        .w_full()
        .min_w(px(0.))
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w(px(0.))
                .gap(px(4.))
                .max_w(px(660.))
                .child(theme::title(title))
                .child(theme::subtitle(subtitle)),
        )
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(8.))
                .child(right),
        )
}

pub fn hint(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(11.5))
        .line_height(px(16.))
        .text_color(c(TEXT_FAINT))
        .child(text.into())
}

pub fn risk_palette(risk: RiskClass) -> (u32, u32, u32) {
    match risk {
        RiskClass::PostQuantumHybrid => (SUCCESS, SUCCESS_TINT, SUCCESS_BORDER),
        RiskClass::ApprovedInterim => (WARNING, WARNING_TINT, WARNING_BORDER),
        RiskClass::AtRisk => (DANGER, DANGER_TINT, DANGER_BORDER),
    }
}

pub fn notice_banner(message: impl Into<SharedString>, tone: Tone) -> Div {
    let (fg, bg, border) = match tone {
        Tone::Info => (TEXT_MUTED, NEUTRAL_TINT, BORDER),
        Tone::Success => (SUCCESS, SUCCESS_TINT, SUCCESS_BORDER),
        Tone::Warning => (WARNING, WARNING_TINT, WARNING_BORDER),
        Tone::Danger => (DANGER, DANGER_TINT, DANGER_BORDER),
    };
    div()
        .flex()
        .flex_row()
        .items_start()
        .gap(px(8.))
        .w_full()
        .px(px(11.))
        .py(px(8.))
        .rounded(px(4.))
        .bg(tint(bg))
        .border_1()
        .border_color(tint(border))
        .child(
            div()
                .flex_none()
                .mt(px(6.))
                .w(px(6.))
                .h(px(6.))
                .rounded(px(3.))
                .bg(c(fg)),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .text_size(px(12.5))
                .line_height(px(18.))
                .text_color(c(fg))
                .child(message.into()),
        )
}

pub fn checkbox(
    id: impl Into<gpui::ElementId>,
    checked: bool,
    on_click: impl Fn(&ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .w(px(16.))
        .h(px(16.))
        .rounded(px(3.))
        .border_1()
        .border_color(if checked { c(ACCENT) } else { c(BORDER_STRONG) })
        .bg(if checked { c(ACCENT) } else { c(SURFACE) })
        .cursor_pointer()
        .hover(move |s| s.border_color(c(ACCENT)))
        .on_click(on_click)
        .when(checked, |el| {
            el.child(
                div()
                    .text_size(px(11.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(c(ACCENT_INK))
                    .line_height(px(14.))
                    .child("✓"),
            )
        })
}

pub fn metric_tile(
    label: &'static str,
    value: String,
    unit: &'static str,
    detail: String,
    value_color: u32,
) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w(px(0.))
        .gap(px(6.))
        .p(px(16.))
        .child(section_label(label))
        .child(
            div()
                .flex()
                .flex_row()
                .items_baseline()
                .gap(px(4.))
                .child(
                    div()
                        .font_family(FONT_MONO)
                        .text_size(px(27.))
                        .line_height(px(31.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(c(value_color))
                        .child(value),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(c(TEXT_FAINT))
                        .child(unit),
                ),
        )
        .child(
            div()
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(c(TEXT_MUTED))
                .child(detail),
        )
}

pub fn vertical_rule() -> Div {
    div().w(px(1.)).self_stretch().bg(c(BORDER))
}
