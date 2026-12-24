//! Operate-mode design tokens and shared GPUI widgets for AegisPQ.
//!
//! Restrained high-contrast slate palette, crisp typographic hierarchy,
//! monospace for fingerprints/key material, and a single cyan accent reserved
//! for primary actions, selection, and focus.

use gpui::prelude::*;
use gpui::{
    ClickEvent, CursorStyle, Div, ElementId, FontWeight, Hsla, SharedString, Stateful, Window, div,
    px, rgb, rgba,
};

use aegispq_crypto_ssh::RiskClass;

// ── Palette ──────────────────────────────────────────────────────────────────
pub const BG: u32 = 0x0B0F14;
pub const SIDEBAR: u32 = 0x0D131A;
pub const TOPBAR: u32 = 0x0D131A;
pub const SURFACE: u32 = 0x111922;
pub const SURFACE_2: u32 = 0x16212C;
pub const SURFACE_3: u32 = 0x1B2937;
pub const BORDER: u32 = 0x22303D;
pub const BORDER_STRONG: u32 = 0x34495C;
pub const TEXT: u32 = 0xE8EEF4;
pub const TEXT_MUTED: u32 = 0x9CB0C0;
pub const TEXT_FAINT: u32 = 0x6E8497;
pub const ACCENT: u32 = 0x4CC2FF;
pub const ACCENT_HOVER: u32 = 0x82D8FF;
pub const ACCENT_INK: u32 = 0x06131C;
pub const ACCENT_TINT: u32 = 0x4CC2FF1F;
pub const ACCENT_BORDER: u32 = 0x4CC2FF66;

pub const SUCCESS: u32 = 0x5AD67D;
pub const SUCCESS_TINT: u32 = 0x3FB95024;
pub const SUCCESS_BORDER: u32 = 0x3FB95066;
pub const WARNING: u32 = 0xE8B84B;
pub const WARNING_TINT: u32 = 0xE3B34124;
pub const WARNING_BORDER: u32 = 0xE3B34166;
pub const DANGER: u32 = 0xFF7B72;
pub const DANGER_TINT: u32 = 0xF8514924;
pub const DANGER_BORDER: u32 = 0xF8514966;
pub const NEUTRAL_TINT: u32 = 0x9CB0C018;

pub const FONT_SANS: &str = "Source Sans 3";
pub const FONT_MONO: &str = "JetBrains Mono";

pub fn c(hex: u32) -> Hsla {
    rgb(hex).into()
}

// ── Status line ─────────────────────────────────────────────────────────────
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Info,
    Success,
    Warning,
    Danger,
}

impl Tone {
    pub const fn color(self) -> u32 {
        match self {
            Tone::Info => TEXT_MUTED,
            Tone::Success => SUCCESS,
            Tone::Warning => WARNING,
            Tone::Danger => DANGER,
        }
    }
}

#[derive(Debug, Clone)]
pub struct StatusMessage {
    pub tone: Tone,
    pub text: String,
}

impl StatusMessage {
    pub fn info(text: impl Into<String>) -> Self {
        Self {
            tone: Tone::Info,
            text: text.into(),
        }
    }

    pub fn success(text: impl Into<String>) -> Self {
        Self {
            tone: Tone::Success,
            text: text.into(),
        }
    }

    pub fn warning(text: impl Into<String>) -> Self {
        Self {
            tone: Tone::Warning,
            text: text.into(),
        }
    }

    pub fn danger(text: impl Into<String>) -> Self {
        Self {
            tone: Tone::Danger,
            text: text.into(),
        }
    }
}

pub fn tint(hex_rgba: u32) -> Hsla {
    rgba(hex_rgba).into()
}

// ── Text helpers ─────────────────────────────────────────────────────────────
pub fn title(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(22.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(c(TEXT))
        .child(text.into())
}

pub fn subtitle(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(13.))
        .text_color(c(TEXT_MUTED))
        .line_height(px(19.))
        .child(text.into())
}

pub fn section_label(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(c(TEXT_FAINT))
        .child(text.into())
}

pub fn badge(label: impl Into<SharedString>, fg: u32, bg: u32, border: u32) -> Div {
    div()
        .flex()
        .items_center()
        .px(px(7.))
        .py(px(2.))
        .rounded(px(3.))
        .bg(tint(bg))
        .border_1()
        .border_color(tint(border))
        .text_size(px(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(c(fg))
        .whitespace_nowrap()
        .child(label.into())
}

pub fn risk_badge(risk: RiskClass) -> Div {
    match risk {
        RiskClass::PostQuantumHybrid => badge(risk.badge(), SUCCESS, SUCCESS_TINT, SUCCESS_BORDER),
        RiskClass::ApprovedInterim => badge(risk.badge(), WARNING, WARNING_TINT, WARNING_BORDER),
        RiskClass::AtRisk => badge(risk.badge(), DANGER, DANGER_TINT, DANGER_BORDER),
    }
}

pub fn tag(label: impl Into<SharedString>) -> Div {
    badge(label, TEXT_MUTED, NEUTRAL_TINT, BORDER)
}

// ── Buttons ──────────────────────────────────────────────────────────────────
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

pub fn button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    kind: ButtonKind,
    disabled: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> Stateful<Div> {
    let label: SharedString = label.into();
    let (bg, hover_bg, fg, border) = match kind {
        ButtonKind::Primary => (c(ACCENT), c(ACCENT_HOVER), c(ACCENT_INK), c(ACCENT)),
        ButtonKind::Secondary => (c(SURFACE_2), c(SURFACE_3), c(TEXT), c(BORDER_STRONG)),
        ButtonKind::Ghost => (c(SURFACE), c(SURFACE_2), c(TEXT_MUTED), c(BORDER)),
        ButtonKind::Danger => (
            tint(DANGER_TINT),
            tint(0xF8514940),
            c(DANGER),
            tint(DANGER_BORDER),
        ),
    };
    let base = div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .h(px(32.))
        .px(px(13.))
        .rounded(px(4.))
        .bg(bg)
        .border_1()
        .border_color(border)
        .text_size(px(13.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(fg)
        .whitespace_nowrap()
        .child(label);
    if disabled {
        base.opacity(0.42).cursor(CursorStyle::Arrow)
    } else {
        base.cursor_pointer()
            .hover(move |s| s.bg(hover_bg).border_color(border))
            .on_click(on_click)
    }
}

/// Small inline action button (used inside dense rows).
pub fn link_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    color: u32,
    disabled: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> Stateful<Div> {
    let label: SharedString = label.into();
    let base = div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .h(px(26.))
        .px(px(9.))
        .rounded(px(4.))
        .border_1()
        .border_color(c(BORDER))
        .bg(c(SURFACE))
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(c(color))
        .whitespace_nowrap()
        .child(label);
    if disabled {
        base.opacity(0.4)
    } else {
        base.cursor_pointer()
            .hover(|s| s.bg(c(SURFACE_3)).border_color(c(BORDER_STRONG)))
            .on_click(on_click)
    }
}

/// Keyboard shortcut chip, e.g. `Ctrl K`.
pub fn kbd(label: impl Into<SharedString>) -> Div {
    div()
        .px(px(6.))
        .py(px(1.))
        .rounded(px(3.))
        .bg(c(SURFACE_2))
        .border_1()
        .border_color(c(BORDER))
        .font_family(FONT_MONO)
        .text_size(px(10.5))
        .text_color(c(TEXT_MUTED))
        .child(label.into())
}

// ── Form fields ──────────────────────────────────────────────────────────────
/// A border-only input surface. Editing is driven by the root key handler; the
/// field shows the value (masked if requested), a placeholder when empty, and
/// an accent caret when active.
pub fn input_field(
    id: impl Into<ElementId>,
    value: &str,
    placeholder: &str,
    active: bool,
    masked: bool,
    mono_font: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> Stateful<Div> {
    let display_owned;
    let display: &str = if value.is_empty() {
        ""
    } else if masked {
        display_owned = "•".repeat(value.chars().count().min(64));
        &display_owned
    } else {
        value
    };
    let border = if active { c(ACCENT) } else { c(BORDER) };
    let bg = if active { c(SURFACE_2) } else { c(SURFACE) };
    let mut text_el = div()
        .flex_1()
        .min_w(px(0.))
        .overflow_hidden()
        .whitespace_nowrap()
        .text_size(px(13.))
        .child(if value.is_empty() {
            div()
                .text_color(c(TEXT_FAINT))
                .child(placeholder.to_owned())
                .into_any_element()
        } else if mono_font {
            div()
                .font_family(FONT_MONO)
                .text_size(px(12.5))
                .text_color(c(TEXT))
                .child(display.to_owned())
                .into_any_element()
        } else {
            div()
                .text_color(c(TEXT))
                .child(display.to_owned())
                .into_any_element()
        });
    let _ = &mut text_el;
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(4.))
        .h(px(34.))
        .px(px(10.))
        .w_full()
        .rounded(px(4.))
        .bg(bg)
        .border_1()
        .border_color(border)
        .cursor(CursorStyle::IBeam)
        .hover(move |s| s.border_color(c(BORDER_STRONG)))
        .on_click(on_click)
        .child(text_el)
        .when(active, |el| {
            el.child(div().w(px(2.)).h(px(18.)).rounded(px(1.)).bg(c(ACCENT)))
        })
}

/// A labelled field wrapper.
pub fn field_group(
    label: impl Into<SharedString>,
    hint: Option<&'static str>,
    control: impl gpui::IntoElement,
) -> Div {
    let mut group = div()
        .flex()
        .flex_col()
        .gap(px(5.))
        .w_full()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .child(section_label(label.into()))
                .when_some(hint, |el, h| {
                    el.child(div().text_size(px(11.)).text_color(c(TEXT_FAINT)).child(h))
                }),
        )
        .child(control);
    group = group.w_full();
    group
}

/// Pill-style toggle used for algorithm selection and segmented controls.
pub fn choice_chip(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    selected: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> Stateful<Div> {
    let label: SharedString = label.into();
    div()
        .id(id)
        .flex()
        .items_center()
        .h(px(28.))
        .px(px(10.))
        .rounded(px(4.))
        .bg(if selected {
            tint(ACCENT_TINT)
        } else {
            c(SURFACE)
        })
        .border_1()
        .border_color(if selected { c(ACCENT) } else { c(BORDER) })
        .text_size(px(12.))
        .font_weight(if selected {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::NORMAL
        })
        .text_color(if selected { c(ACCENT) } else { c(TEXT_MUTED) })
        .cursor_pointer()
        .hover(|s| s.border_color(c(BORDER_STRONG)))
        .on_click(on_click)
        .child(label)
}

/// Standard panel: one full border, small radius, no nested cards.
pub fn panel() -> Div {
    div()
        .flex()
        .flex_col()
        .bg(c(SURFACE))
        .border_1()
        .border_color(c(BORDER))
        .rounded(px(6.))
}

pub fn empty_state(
    heading: impl Into<SharedString>,
    body: impl Into<SharedString>,
    action: Option<gpui::AnyElement>,
) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(8.))
        .w_full()
        .py(px(56.))
        .px(px(24.))
        .child(
            div()
                .text_size(px(16.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(c(TEXT))
                .child(heading.into()),
        )
        .child(
            div()
                .text_size(px(13.))
                .text_color(c(TEXT_MUTED))
                .text_center()
                .max_w(px(440.))
                .line_height(px(19.))
                .child(body.into()),
        )
        .when_some(action, |el, a| el.child(div().mt(px(8.)).child(a)))
}
