//! Persistent application chrome: sidebar, top bar, status bar.

use gpui::prelude::*;
use gpui::{ClickEvent, Context, Div, FontWeight, div, px};

use aegispq_crypto_ssh::audit::RiskClass;

use crate::app::{AegisApp, View};
use crate::theme::{self, *};

fn sidebar_label(view: View) -> &'static str {
    match view {
        View::Audit => "Security Audit",
        View::Keys => "SSH Keys",
        View::Vault => "Secret Vault",
        View::Hosts => "SSH Hosts",
    }
}

pub fn sidebar(app: &AegisApp, cx: &mut Context<AegisApp>) -> Div {
    let open_items = app
        .audit
        .total()
        .saturating_sub(app.audit.count(RiskClass::PostQuantumHybrid));
    let vault_text = match (&app.vault, app.vault_exists) {
        (Some(vault), _) => format!("{} open", vault.entries().len()),
        (None, true) => "Locked".to_owned(),
        (None, false) => "Set up".to_owned(),
    };
    let vault_color = if app.vault.is_some() {
        SUCCESS
    } else {
        TEXT_FAINT
    };

    let rows: Vec<(View, String, u32)> = vec![
        (
            View::Audit,
            if open_items > 0 {
                format!("{open_items} open")
            } else {
                "clear".to_owned()
            },
            if open_items > 0 { DANGER } else { SUCCESS },
        ),
        (
            View::Keys,
            format!("{} in ~/.ssh", app.audit.total()),
            TEXT_FAINT,
        ),
        (View::Vault, vault_text, vault_color),
        (
            View::Hosts,
            format!("{} hosts", app.ssh_config.concrete_hosts().count()),
            TEXT_FAINT,
        ),
    ];

    let mut nav = div().flex().flex_col().gap(px(2.)).px(px(10.));
    for (idx, (view, count, count_color)) in rows.into_iter().enumerate() {
        let selected = app.view == view;
        nav = nav.child(
            div()
                .id(format!("nav-{}", view.short_label()))
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.))
                .h(px(36.))
                .px(px(8.))
                .rounded(px(5.))
                .cursor_pointer()
                .when(selected, |el| el.bg(c(SURFACE_2)))
                .hover(move |s| s.bg(c(SURFACE)))
                .on_click(
                    cx.listener(move |this, _: &ClickEvent, _, cx| this.switch_view(view, cx)),
                )
                .child(
                    div()
                        .w(px(2.))
                        .h(px(18.))
                        .rounded(px(1.))
                        .when(selected, |el| el.bg(c(ACCENT))),
                )
                .child(
                    div()
                        .w(px(16.))
                        .font_family(FONT_MONO)
                        .text_size(px(10.))
                        .text_color(c(if selected { ACCENT } else { TEXT_FAINT }))
                        .child(format!("{:02}", idx + 1)),
                )
                .child(
                    div()
                        .flex_1()
                        .text_size(px(13.))
                        .font_weight(if selected {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(c(if selected { TEXT } else { TEXT_MUTED }))
                        .child(sidebar_label(view)),
                )
                .child(
                    div()
                        .font_family(FONT_MONO)
                        .text_size(px(10.))
                        .text_color(c(count_color))
                        .child(count),
                ),
        );
    }

    div()
        .flex()
        .flex_col()
        .flex_none()
        .w(px(232.))
        .h_full()
        .bg(c(SIDEBAR))
        .border_r_1()
        .border_color(c(BORDER))
        // Brand
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .h(px(56.))
                .px(px(16.))
                .border_b_1()
                .border_color(c(BORDER))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(28.))
                        .h(px(28.))
                        .rounded(px(6.))
                        .bg(tint(ACCENT_TINT))
                        .border_1()
                        .border_color(tint(ACCENT_BORDER))
                        .child(
                            div()
                                .font_family(FONT_MONO)
                                .font_weight(FontWeight::BOLD)
                                .text_size(px(14.))
                                .text_color(c(ACCENT))
                                .child("A"),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .text_size(px(14.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(c(TEXT))
                                .child("AegisPQ"),
                        )
                        .child(
                            div()
                                .text_size(px(10.5))
                                .text_color(c(TEXT_FAINT))
                                .child("Post-Quantum SSH Defense"),
                        ),
                ),
        )
        // Navigation
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .pt(px(16.))
                .child(div().px(px(18.)).child(section_label("WORKSPACE")))
                .child(nav),
        )
        // Bottom context
        .child(div().flex_1())
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .p(px(12.))
                .border_t_1()
                .border_color(c(BORDER))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .px(px(6.))
                        .py(px(4.))
                        .child(section_label("OFFLINE BY DESIGN"))
                        .child(
                            div()
                                .text_size(px(11.5))
                                .line_height(px(16.))
                                .text_color(c(TEXT_MUTED))
                                .child("Keys, host config, and vault never leave this machine."),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .px(px(6.))
                        .child(
                            div()
                                .text_size(px(10.5))
                                .text_color(c(TEXT_FAINT))
                                .child(format!("AegisPQ v{}", env!("CARGO_PKG_VERSION"))),
                        )
                        .child(kbd("Ctrl K")),
                ),
        )
}

pub fn topbar(app: &AegisApp, cx: &mut Context<AegisApp>) -> Div {
    div()
        .flex()
        .flex_none()
        .flex_row()
        .items_center()
        .justify_between()
        .h(px(52.))
        .px(px(24.))
        .bg(c(TOPBAR))
        .border_b_1()
        .border_color(c(BORDER))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(
                    div()
                        .text_size(px(11.5))
                        .text_color(c(TEXT_FAINT))
                        .child("AegisPQ"),
                )
                .child(
                    div()
                        .text_size(px(11.5))
                        .text_color(c(TEXT_FAINT))
                        .child("/"),
                )
                .child(
                    div()
                        .text_size(px(12.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(c(TEXT))
                        .child(app.view.label()),
                ),
        )
        .child(
            div()
                .id("palette-trigger")
                .flex()
                .items_center()
                .gap(px(8.))
                .h(px(30.))
                .px(px(10.))
                .rounded(px(5.))
                .bg(c(SURFACE))
                .border_1()
                .border_color(c(BORDER))
                .cursor_pointer()
                .hover(|s| s.border_color(c(BORDER_STRONG)).bg(c(SURFACE_2)))
                .on_click(
                    cx.listener(|this, _: &ClickEvent, window, cx| this.open_palette(window, cx)),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(c(TEXT_MUTED))
                        .child("Command palette"),
                )
                .child(kbd("Ctrl K")),
        )
}

pub fn status_bar(app: &AegisApp, cx: &mut Context<AegisApp>) -> gpui::Stateful<Div> {
    let tone = app.status.tone;
    let clip = app
        .clipboard_seconds_left()
        .map(|s| format!("Clipboard clears in {s}s"));
    let vault = match &app.vault {
        Some(vault) => {
            let idle = app.last_activity.elapsed().as_secs();
            let left = crate::app::AUTO_LOCK_SECS.saturating_sub(idle);
            format!(
                "Vault open · {} entries · locks in {}:{:02}",
                vault.entries().len(),
                left / 60,
                left % 60
            )
        }
        None => "Vault locked".to_owned(),
    };

    let mut right = div().flex().items_center().gap(px(14.)).flex_none();
    if let Some(text) = clip {
        right = right.child(
            div()
                .flex()
                .items_center()
                .gap(px(5.))
                .child(div().w(px(6.)).h(px(6.)).rounded(px(3.)).bg(c(ACCENT)))
                .child(div().text_size(px(11.5)).text_color(c(ACCENT)).child(text)),
        );
    }
    right = right.child(
        div()
            .flex()
            .items_center()
            .gap(px(5.))
            .child(
                div()
                    .w(px(6.))
                    .h(px(6.))
                    .rounded(px(3.))
                    .bg(c(if app.vault.is_some() {
                        SUCCESS
                    } else {
                        TEXT_FAINT
                    })),
            )
            .child(
                div()
                    .text_size(px(11.5))
                    .text_color(c(TEXT_MUTED))
                    .child(vault),
            ),
    );

    div()
        .id("status-bar")
        .flex()
        .flex_none()
        .items_center()
        .justify_between()
        .gap(px(16.))
        .h(px(28.))
        .px(px(16.))
        .bg(c(TOPBAR))
        .border_t_1()
        .border_color(c(BORDER))
        .on_click(cx.listener(|_this, _: &ClickEvent, _, _| {}))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(7.))
                .min_w(px(0.))
                .child(
                    div()
                        .flex_none()
                        .w(px(6.))
                        .h(px(6.))
                        .rounded(px(3.))
                        .bg(c(tone.color())),
                )
                .child(
                    div()
                        .text_size(px(11.5))
                        .text_color(c(TEXT_MUTED))
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .child(app.status.text.clone()),
                ),
        )
        .child(right)
}

/// Shared off-state color for empty picks (kept here so screens stay terse).
#[allow(dead_code)]
pub fn muted_rule() -> Div {
    div().h(px(1.)).w_full().bg(c(theme::BORDER))
}
