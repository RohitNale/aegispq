//! Modal overlays: Ctrl/Cmd+K command palette and the migration result sheet.

use gpui::prelude::*;
use gpui::{ClickEvent, Context, Div, FontWeight, div, img, rgba};

use crate::app::{AegisApp, COMMAND_K, MigrateState, UpdateStatus};
use crate::theme::{self, *};
use crate::ui;
use crate::ui::px;

fn key_hint(key: &'static str, label: &'static str) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(5.))
        .child(kbd(key))
        .child(
            div()
                .text_size(px(11.))
                .text_color(c(TEXT_FAINT))
                .child(label),
        )
}

fn backdrop() -> Div {
    let overlay_bg = if theme::is_dark() {
        0x04080dc4
    } else {
        0x0f172066
    };
    div()
        .absolute()
        .top(px(0.))
        .left(px(0.))
        .right(px(0.))
        .bottom(px(0.))
        .flex()
        .justify_center()
        .items_start()
        .bg(rgba(overlay_bg))
}

pub fn palette_overlay(app: &AegisApp, cx: &mut Context<AegisApp>) -> Div {
    let items = app.filtered_palette();
    let selected_idx = app.palette_selection.min(items.len().saturating_sub(1));

    let input_row = div()
        .id("palette-input")
        .flex()
        .items_center()
        .gap(px(10.))
        .h(px(48.))
        .px(px(14.))
        .flex_none()
        .border_b_1()
        .border_color(c(BORDER))
        .cursor_text()
        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
            this.focus_input(crate::app::InputTarget::Palette, window, cx)
        }))
        .child(
            div()
                .font_family(FONT_MONO)
                .text_size(px(15.))
                .text_color(c(ACCENT))
                .child("›"),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .text_size(px(14.))
                .text_color(c(if app.palette_query.is_empty() {
                    TEXT_FAINT
                } else {
                    TEXT
                }))
                .whitespace_nowrap()
                .overflow_hidden()
                .child(if app.palette_query.is_empty() {
                    "Type a command or view name…".to_owned()
                } else {
                    app.palette_query.clone()
                }),
        )
        .child(div().w(px(2.)).h(px(18.)).rounded(px(1.)).bg(c(ACCENT)))
        .child(kbd("Esc"));

    let mut list = div()
        .id("palette-list")
        .flex()
        .flex_col()
        .py(px(6.))
        .max_h(px(336.))
        .overflow_y_scroll();
    if items.is_empty() {
        list = list.child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .px(px(16.))
                .py(px(18.))
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(c(TEXT))
                        .child("No commands match"),
                )
                .child(ui::hint(
                    "Try “audit”, “vault”, “hosts”, “rescan”, or “lock”.",
                )),
        );
    }
    for (pos, item) in items.iter().enumerate() {
        let selected = pos == selected_idx;
        let action = item.action;
        list = list.child(
            div()
                .id(format!("palette-item-{pos}"))
                .flex()
                .items_center()
                .gap(px(10.))
                .h(px(36.))
                .px(px(12.))
                .mx(px(4.))
                .rounded(px(4.))
                .cursor_pointer()
                .when(selected, |el| el.bg(tint(ACCENT_TINT)))
                .hover(move |s| s.bg(c(if selected { SURFACE_2 } else { SURFACE })))
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    this.execute_palette(action, window, cx)
                }))
                .child(
                    div()
                        .w(px(2.))
                        .h(px(16.))
                        .rounded(px(1.))
                        .when(selected, |el| el.bg(c(ACCENT))),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .text_size(px(13.))
                        .text_color(c(if selected { TEXT } else { TEXT_MUTED }))
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .child(item.label),
                )
                .child(kbd(item.hint)),
        );
    }

    let footer = div()
        .flex()
        .items_center()
        .gap(px(14.))
        .h(px(36.))
        .px(px(14.))
        .flex_none()
        .border_t_1()
        .border_color(c(BORDER))
        .child(key_hint("↑↓", "Navigate"))
        .child(key_hint("Enter", "Run"))
        .child(key_hint("Esc", "Close"))
        .child(
            div().flex_1().flex().justify_end().child(
                div()
                    .text_size(px(11.))
                    .text_color(c(TEXT_FAINT))
                    .child(format!("{COMMAND_K} toggles")),
            ),
        );

    backdrop().pt(px(84.)).child(
        div()
            .flex()
            .flex_col()
            .w(px(580.))
            .bg(c(SURFACE))
            .border_1()
            .border_color(c(BORDER_STRONG))
            .rounded(px(8.))
            .overflow_hidden()
            .shadow_lg()
            .child(input_row)
            .child(list)
            .child(footer),
    )
}

pub fn update_overlay(status: &UpdateStatus, cx: &mut Context<AegisApp>) -> Div {
    let (title, message) = match status {
        UpdateStatus::Checking => (
            "Checking for updates",
            "Contacting the official AegisPQ GitHub Releases API…",
        ),
        UpdateStatus::Complete(release) if release.update_available => (
            "An update is available",
            "A newer published release is available for download.",
        ),
        UpdateStatus::Complete(_) => (
            "You're up to date",
            "This installation matches the latest published release.",
        ),
        UpdateStatus::Failed(_) => ("Update check failed", "The release could not be checked."),
    };
    let mut panel = div()
        .flex()
        .flex_col()
        .w(px(480.))
        .gap(px(14.))
        .p(px(20.))
        .bg(c(SURFACE))
        .border_1()
        .border_color(c(BORDER_STRONG))
        .rounded(px(8.))
        .shadow_lg()
        .child(
            div()
                .flex()
                .items_start()
                .justify_between()
                .gap(px(12.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .child(
                            div()
                                .text_size(px(18.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(c(TEXT))
                                .child(title),
                        )
                        .child(ui::hint(message)),
                )
                .child(theme::link_button(
                    "update-close",
                    "Close",
                    TEXT_MUTED,
                    false,
                    cx.listener(|this, _: &ClickEvent, _, cx| this.close_update_status(cx)),
                )),
        );

    match status {
        UpdateStatus::Checking => {
            panel = panel.child(ui::notice_banner(
                "No network request is made on startup; this check runs only after you ask for it.",
                Tone::Info,
            ));
        }
        UpdateStatus::Failed(error) => {
            panel = panel.child(ui::notice_banner(error.clone(), Tone::Danger));
        }
        UpdateStatus::Complete(release) => {
            let detail = format!(
                "Installed v{} · latest v{}",
                release.current_version, release.latest_version
            );
            let release_url = release.release_url.clone();
            panel = panel
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(10.))
                        .child(ui::notice_banner(
                            detail,
                            if release.update_available {
                                Tone::Warning
                            } else {
                                Tone::Success
                            },
                        ))
                        .child(theme::button(
                            "update-release-link",
                            "View release notes and downloads",
                            theme::ButtonKind::Primary,
                            false,
                            cx.listener(move |_, _: &ClickEvent, _, cx| cx.open_url(&release_url)),
                        )),
                )
                .child(ui::hint(
                    "Downloads are opened on GitHub; AegisPQ does not download or install updates.",
                ));
            if let Some(checksums_url) = release.checksums_url.clone() {
                panel = panel.child(theme::button(
                    "update-checksums-link",
                    "View published SHA256SUMS",
                    theme::ButtonKind::Secondary,
                    false,
                    cx.listener(move |_, _: &ClickEvent, _, cx| cx.open_url(&checksums_url)),
                ));
            } else {
                panel = panel.child(ui::hint(
                    "This release does not publish a SHA256SUMS asset.",
                ));
            }
        }
    }

    backdrop().pt(px(84.)).child(panel)
}

pub fn about_overlay(cx: &mut Context<AegisApp>) -> Div {
    backdrop().pt(px(84.)).child(
        div()
            .flex()
            .flex_col()
            .items_center()
            .w(px(420.))
            .gap(px(12.))
            .p(px(22.))
            .bg(c(SURFACE))
            .border_1()
            .border_color(c(BORDER_STRONG))
            .rounded(px(8.))
            .shadow_lg()
            .child(img(crate::assets::logo_image()).w(px(72.)).h(px(72.)))
            .child(
                div()
                    .text_size(px(20.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(c(TEXT))
                    .child("AegisPQ"),
            )
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(c(TEXT_MUTED))
                    .child("Post-Quantum SSH Defense"),
            )
            .child(ui::hint(format!(
                "Version {} · local-first desktop security",
                env!("CARGO_PKG_VERSION")
            )))
            .child(theme::link_button(
                "about-close",
                "Close",
                TEXT_MUTED,
                false,
                cx.listener(|this, _: &ClickEvent, _, cx| this.close_about(cx)),
            )),
    )
}

pub fn migrate_overlay(state: &MigrateState, cx: &mut Context<AegisApp>) -> Div {
    let record = &state.record;
    let result = state.result.as_ref();
    let failed = state.error.is_some() && result.is_none();

    let title = if failed {
        "Migration could not start"
    } else if state.bound {
        "Migrated to Hybrid PQC"
    } else if result.is_some() {
        "Replacement key ready"
    } else {
        "Migrating to Hybrid PQC"
    };

    let header = div()
        .flex()
        .items_start()
        .justify_between()
        .gap(px(12.))
        .w_full()
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(section_label("1-CLICK HYBRID PQC REPLACEMENT"))
                .child(
                    div()
                        .text_size(px(18.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(c(TEXT))
                        .child(title),
                ),
        )
        .child(theme::link_button(
            "migrate-close-x",
            "Close",
            TEXT_MUTED,
            false,
            cx.listener(|this, _: &ClickEvent, _, cx| this.close_migrate(cx)),
        ));

    let old_block = div()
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
                .child(section_label("REPLACING"))
                .child(theme::risk_badge(record.risk)),
        )
        .child(ui::mono_block(
            &[crate::app::short_fingerprint(&record.fingerprint)],
            12.,
            TEXT,
        ))
        .child(
            div()
                .font_family(FONT_MONO)
                .text_size(px(11.))
                .text_color(c(TEXT_FAINT))
                .child(crate::app::truncate_middle(
                    &record.path.display().to_string(),
                    58,
                )),
        )
        .child(
            div()
                .text_size(px(11.5))
                .text_color(c(TEXT_MUTED))
                .child(format!("{} · {}", record.algorithm_label, record.comment)),
        );

    let mut body = div()
        .id("migrate-body")
        .flex()
        .flex_col()
        .gap(px(14.))
        .w_full()
        .p(px(18.))
        .max_h(px(520.))
        .overflow_y_scroll()
        .child(header);

    if let Some(err) = &state.error {
        body = body.child(ui::notice_banner(err.clone(), Tone::Danger));
    }

    if let Some(result) = result {
        let new_block = div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .w_full()
            .pt(px(2.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(section_label("NEW HYBRID KEY"))
                    .child(theme::badge(
                        "Hybrid PQC Safe",
                        SUCCESS,
                        SUCCESS_TINT,
                        SUCCESS_BORDER,
                    )),
            )
            .child(
                div()
                    .text_size(px(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(c(TEXT))
                    .child("ML-DSA-44 + Ed25519 (ssh-mldsa44-ed25519)"),
            )
            .child(ui::mono_block(
                &ui::chunked(&result.new_fingerprint, 42),
                11.5,
                TEXT,
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(c(TEXT_MUTED))
                            .child(format!(
                                "Private: {}",
                                crate::app::truncate_middle(
                                    &result.new_private_path.display().to_string(),
                                    56
                                )
                            )),
                    )
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(c(TEXT_MUTED))
                            .child(format!(
                                "Public: {}",
                                crate::app::truncate_middle(
                                    &result.new_public_path.display().to_string(),
                                    56
                                )
                            )),
                    ),
            );

        let binding: gpui::AnyElement = if result.affected_hosts.is_empty() {
            ui::notice_banner(
                "No host in ~/.ssh/config referenced the old key, so no config edits were needed. Open SSH Hosts to point the right hosts at the new IdentityFile.",
                Tone::Info,
            )
            .into_any_element()
        } else if state.bound {
            ui::notice_banner(
                state.bound_message.clone().unwrap_or_else(|| {
                    format!(
                        "Bound {} host{} to the new key.",
                        result.affected_hosts.len(),
                        if result.affected_hosts.len() == 1 {
                            ""
                        } else {
                            "s"
                        }
                    )
                }),
                Tone::Success,
            )
            .into_any_element()
        } else {
            theme::button(
                "migrate-bind",
                format!(
                    "Bind {} host{} now",
                    result.affected_hosts.len(),
                    if result.affected_hosts.len() == 1 {
                        ""
                    } else {
                        "s"
                    }
                ),
                ButtonKind::Primary,
                false,
                cx.listener(|this, _: &ClickEvent, _, cx| this.bind_migrated_hosts(cx)),
            )
            .into_any_element()
        };

        body = body
            .child(old_block)
            .child(div().h(px(1.)).w_full().bg(c(BORDER)))
            .child(new_block)
            .child(binding)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .w_full()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(section_label("NEW PUBLIC KEY"))
                            .child(ui::hint("Give this to servers from Hosts")),
                    )
                    .child(
                        div()
                            .id("migrate-pubkey")
                            .flex()
                            .w_full()
                            .p(px(9.))
                            .rounded(px(4.))
                            .bg(c(BG))
                            .border_1()
                            .border_color(c(BORDER))
                            .max_h(px(96.))
                            .overflow_y_scroll()
                            .child(ui::mono_block(
                                &ui::chunked(&result.new_public_key, 62),
                                10.5,
                                TEXT_MUTED,
                            )),
                    ),
            );
    } else if failed {
        body = body.child(old_block);
    } else {
        body = body.child(old_block).child(ui::hint(
            "Generating the replacement key and binding hosts…",
        ));
    }

    let footer = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .w_full()
        .px(px(18.))
        .py(px(12.))
        .flex_none()
        .border_t_1()
        .border_color(c(BORDER))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .when(result.is_some(), |el| {
                    el.child(theme::link_button(
                        "migrate-copy-pub",
                        "Copy public key",
                        ACCENT,
                        false,
                        cx.listener(|this, _: &ClickEvent, _, cx| this.copy_migrate_public(cx)),
                    ))
                }),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(theme::button(
                    "migrate-done",
                    "Done",
                    ButtonKind::Primary,
                    false,
                    cx.listener(|this, _: &ClickEvent, _, cx| this.close_migrate(cx)),
                ))
                .when(result.is_some(), |el| {
                    el.child(theme::button(
                        "migrate-open-hosts",
                        "Open SSH Hosts",
                        ButtonKind::Secondary,
                        false,
                        cx.listener(|this, _: &ClickEvent, _, cx| this.open_migrate_to_hosts(cx)),
                    ))
                }),
        );

    backdrop().pt(px(64.)).child(
        div()
            .flex()
            .flex_col()
            .w(px(600.))
            .bg(c(SURFACE))
            .border_1()
            .border_color(c(BORDER_STRONG))
            .rounded(px(8.))
            .overflow_hidden()
            .shadow_lg()
            .child(body)
            .child(footer),
    )
}
