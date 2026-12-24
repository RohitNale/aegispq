//! Operate-mode design tokens and shared GPUI widgets for AegisPQ.
//!
//! Restrained high-contrast slate palette, crisp typographic hierarchy,
//! monospace for fingerprints/key material, and a single cyan accent reserved
//! for primary actions, selection, and focus.

use std::sync::atomic::{AtomicBool, AtomicU16, Ordering};

use gpui::prelude::*;
use gpui::{
    App, ClickEvent, CursorStyle, Div, ElementId, FontWeight, Hsla, SharedString, Stateful, Window,
    div, rgb, rgba,
};
use gpui_kit::component::{Theme, ThemeMode};

use aegispq_crypto_ssh::RiskClass;

static ZOOM_PERCENT: AtomicU16 = AtomicU16::new(100);

/// Set the UI zoom percentage, clamped to `[80, 160]`.
pub fn set_zoom_percent(percent: u16) -> u16 {
    let percent = percent.clamp(80, 160);
    ZOOM_PERCENT.store(percent, Ordering::Relaxed);
    percent
}

/// Current UI zoom percentage.
pub fn zoom_percent() -> u16 {
    ZOOM_PERCENT.load(Ordering::Relaxed)
}

/// Scale a logical pixel value by the current UI zoom percentage.
pub fn px(value: f32) -> gpui::Pixels {
    gpui::px(value * f32::from(zoom_percent()) / 100.0)
}

// ── Appearance ───────────────────────────────────────────────────────────────
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Appearance {
    Light,
    #[default]
    Dark,
    System,
}

impl Appearance {
    pub const ALL: [Appearance; 3] = [Appearance::Light, Appearance::Dark, Appearance::System];

    pub const fn label(self) -> &'static str {
        match self {
            Appearance::Light => "Light",
            Appearance::Dark => "Dark",
            Appearance::System => "System",
        }
    }

    pub fn resolves_dark(self, window: Option<&Window>, cx: &App) -> bool {
        match self {
            Appearance::Light => false,
            Appearance::Dark => true,
            Appearance::System => matches!(
                window
                    .map(|w| w.appearance())
                    .unwrap_or_else(|| cx.window_appearance()),
                gpui::WindowAppearance::Dark | gpui::WindowAppearance::VibrantDark
            ),
        }
    }
}

static IS_DARK: AtomicBool = AtomicBool::new(true);

pub fn is_dark() -> bool {
    IS_DARK.load(Ordering::Relaxed)
}

/// Apply the requested appearance to both AegisPQ's palette and GPUI Kit's
/// global theme so TitleBar, window controls, buttons, and popup menus match.
pub fn apply_appearance(appearance: Appearance, window: Option<&Window>, cx: &mut App) -> bool {
    let dark = appearance.resolves_dark(window, cx);
    IS_DARK.store(dark, Ordering::Relaxed);
    sync_gpui_theme(dark, cx);
    dark
}

/// Project AegisPQ's active Light or Dark tokens onto GPUI Kit's global theme.
pub fn sync_gpui_theme(dark: bool, cx: &mut App) {
    let mode = if dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    Theme::change(mode, None, cx);
    Theme::update(cx, |theme| {
        theme.background = c(BG);
        theme.foreground = c(TEXT);
        theme.popover = c(SURFACE);
        theme.popover_foreground = c(TEXT);
        theme.title_bar = c(TOPBAR);
        theme.title_bar_border = c(BORDER);
        theme.secondary = c(SURFACE_2);
        theme.secondary_foreground = c(TEXT);
        theme.secondary_hover = c(SURFACE_3);
        theme.secondary_active = c(BORDER);
        theme.muted = c(SURFACE_2);
        theme.muted_foreground = c(TEXT_MUTED);
        theme.accent = c(SURFACE_2);
        theme.accent_foreground = c(TEXT);
        theme.primary = c(ACCENT);
        theme.primary_foreground = c(ACCENT_INK);
        theme.primary_hover = c(ACCENT_HOVER);
        theme.danger = c(DANGER);
        theme.danger_foreground = rgb(0xFFFFFF).into();
        theme.danger_hover = c(DANGER);
        theme.danger_active = c(DANGER);
        theme.border = c(BORDER);
        theme.input = c(BORDER);
        theme.ring = c(ACCENT);
        theme.font_family = FONT_SANS.into();
        theme.mono_font_family = FONT_MONO.into();
    });
}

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
    if is_dark() {
        return rgb(hex).into();
    }
    let mapped = match hex {
        BG => 0xF4F7FA,
        SIDEBAR => 0xECF1F6,
        SURFACE => 0xFFFFFF,
        SURFACE_2 => 0xE8EEF4,
        SURFACE_3 => 0xDCE4EC,
        BORDER => 0xCFD8E2,
        BORDER_STRONG => 0x9FB0C2,
        TEXT => 0x0F1720,
        TEXT_MUTED => 0x425466,
        TEXT_FAINT => 0x5E7285,
        ACCENT => 0x0277BD,
        ACCENT_HOVER => 0x015D94,
        ACCENT_INK => 0xFFFFFF,
        SUCCESS => 0x1B7F37,
        WARNING => 0x9A6700,
        DANGER => 0xC62828,
        other => other,
    };
    rgb(mapped).into()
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
    if is_dark() {
        return rgba(hex_rgba).into();
    }
    let mapped = match hex_rgba {
        ACCENT_TINT => 0x0277BD1A,
        ACCENT_BORDER => 0x0277BD55,
        SUCCESS_TINT => 0x1B7F3718,
        SUCCESS_BORDER => 0x1B7F374D,
        WARNING_TINT => 0x9A670018,
        WARNING_BORDER => 0x9A67004D,
        DANGER_TINT => 0xC6282818,
        DANGER_BORDER => 0xC628284D,
        0xF8514940 => 0xC6282829,
        NEUTRAL_TINT => 0x42546614,
        other => other,
    };
    rgba(mapped).into()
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
