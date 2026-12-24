//! SSH host inventory from `~/.ssh/config`: filtered list, reachability test,
//! and safe IdentityFile rotation with backup-before-write.

use gpui::prelude::*;
use gpui::{AnyElement, ClickEvent, Context, Div, FontWeight, IntoElement, div};

use aegispq_ssh_config::HostEntry;

use crate::app::{AegisApp, InputTarget};
use crate::theme::{self, *};
use crate::ui;
use crate::ui::px;

fn cell_label(value: impl Into<gpui::SharedString>, color: u32) -> Div {
    div()
        .text_size(px(12.5))
        .text_color(c(color))
        .whitespace_nowrap()
        .overflow_hidden()
        .child(value.into())
}

fn host_row(
    idx: usize,
    host: &HostEntry,
    app: &AegisApp,
    cx: &mut Context<AegisApp>,
) -> gpui::Stateful<Div> {
    let selected = app.host_selected.contains(&idx);

    // Alias + secondary line
    let alias = host.alias();
    let secondary = if let Some(jump) = &host.proxy_jump {
        format!("via {jump}")
    } else if host.patterns.len() > 1 {
        format!("{} patterns", host.patterns.len())
    } else {
        host.patterns.first().cloned().unwrap_or_default()
    };

    // Destination
    let hostname = host.connect_host();
    let user_line = format!(
        "{} · port {}",
        host.user.as_deref().unwrap_or("(current user)"),
        host.connect_port()
    );

    // IdentityFile
    let (identity_text, identity_color) = match host.identity_files.len() {
        0 => ("not set".to_owned(), TEXT_FAINT),
        1 => (
            crate::app::truncate_middle(&host.identity_files[0], 24),
            TEXT_MUTED,
        ),
        n => (
            format!(
                "{} (+{} more)",
                crate::app::truncate_middle(&host.identity_files[0], 14),
                n - 1
            ),
            TEXT_MUTED,
        ),
    };

    // Connection test status
    let testing = app.host_testing == Some(idx);
    let status: AnyElement = if testing {
        div()
            .text_size(px(11.5))
            .text_color(c(WARNING))
            .child("Testing…")
            .into_any_element()
    } else if let Some(result) = app.host_results.get(&idx) {
        if result.reachable {
            theme::badge(
                format!("REACHABLE · {} ms", result.latency_ms),
                SUCCESS,
                SUCCESS_TINT,
                SUCCESS_BORDER,
            )
            .into_any_element()
        } else {
            theme::badge("UNREACHABLE", DANGER, DANGER_TINT, DANGER_BORDER).into_any_element()
        }
    } else {
        div()
            .text_size(px(11.5))
            .text_color(c(TEXT_FAINT))
            .child("Not tested")
            .into_any_element()
    };
    let detail_line = app
        .host_results
        .get(&idx)
        .map(|r| crate::app::truncate_middle(&r.detail, 30))
        .unwrap_or_default();

    div()
        .id(format!("host-row-{idx}"))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(12.))
        .w_full()
        .px(px(14.))
        .py(px(10.))
        .when(selected, |el| el.bg(tint(ACCENT_TINT)))
        .when(!selected, |el| el.bg(c(SURFACE)))
        .child(ui::checkbox(
            format!("host-check-{idx}"),
            selected,
            cx.listener(move |this, _: &ClickEvent, _, cx| this.toggle_host_selected(idx, cx)),
        ))
        // Alias
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .gap(px(2.))
                .child(
                    div()
                        .font_family(FONT_MONO)
                        .text_size(px(12.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(c(TEXT))
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .child(alias),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(c(TEXT_FAINT))
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .child(secondary),
                ),
        )
        // Destination
        .child(
            div()
                .flex()
                .flex_col()
                .flex_none()
                .w(px(140.))
                .min_w(px(0.))
                .overflow_hidden()
                .gap(px(2.))
                .child(cell_label(hostname, TEXT_MUTED))
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(c(TEXT_FAINT))
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .child(user_line),
                ),
        )
        // Identity
        .child(
            div()
                .flex()
                .flex_col()
                .flex_none()
                .w(px(136.))
                .min_w(px(0.))
                .overflow_hidden()
                .gap(px(2.))
                .child(
                    div()
                        .font_family(FONT_MONO)
                        .text_size(px(11.5))
                        .text_color(c(identity_color))
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .child(identity_text),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(c(TEXT_FAINT))
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .child("IdentityFile"),
                ),
        )
        // Status
        .child(
            div()
                .flex()
                .flex_col()
                .flex_none()
                .w(px(128.))
                .min_w(px(0.))
                .overflow_hidden()
                .items_start()
                .gap(px(3.))
                .child(status)
                .when(!detail_line.is_empty(), |el| {
                    el.child(
                        div()
                            .text_size(px(10.5))
                            .text_color(c(TEXT_FAINT))
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .child(detail_line),
                    )
                }),
        )
        // Action
        .child(
            div()
                .flex()
                .flex_none()
                .w(px(52.))
                .justify_end()
                .child(theme::link_button(
                    format!("host-test-{idx}"),
                    "Test",
                    ACCENT,
                    testing,
                    cx.listener(move |this, _: &ClickEvent, _, cx| this.test_host(idx, cx)),
                )),
        )
}

pub fn view(app: &AegisApp, cx: &mut Context<AegisApp>) -> AnyElement {
    let concrete_total = app.ssh_config.concrete_hosts().count();
    let wildcard_total = app.ssh_config.hosts().len() - concrete_total;
    let visible = app.visible_hosts();
    let filter_active = app.active_input == Some(InputTarget::HostFilter);

    let header = ui::page_header(
        "SSH hosts",
        "Manage the Host blocks in ~/.ssh/config. Rotate IdentityFile across selected hosts with an atomic write and a timestamped backup of the original file.",
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(kbd("Ctrl R"))
            .child(theme::button(
                "hosts-reload",
                "Reload config",
                ButtonKind::Secondary,
                false,
                cx.listener(|this, _: &ClickEvent, _, cx| this.reload_hosts(cx)),
            )),
    );

    let config_line = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .child(
            div()
                .text_size(px(11.5))
                .text_color(c(TEXT_FAINT))
                .child("Config source"),
        )
        .child(
            div()
                .font_family(FONT_MONO)
                .text_size(px(11.5))
                .text_color(c(TEXT_MUTED))
                .child(app.config_path.display().to_string()),
        );

    let load_error: AnyElement = match &app.host_load_error {
        Some(err) => ui::notice_banner(err.clone(), Tone::Danger).into_any_element(),
        None => div().into_any_element(),
    };

    let filter_panel = theme::panel()
        .flex_row()
        .items_center()
        .gap(px(10.))
        .p(px(12.))
        .child(div().flex_1().min_w(px(0.)).child(theme::input_field(
            "host-filter",
            &app.host_filter,
            "Filter by alias, hostname, or user…",
            filter_active,
            false,
            false,
            cx.listener(|this, _: &ClickEvent, window, cx| {
                this.focus_input(InputTarget::HostFilter, window, cx)
            }),
        )))
        .child(theme::button(
            "host-select-all",
            if !visible.is_empty() && visible.iter().all(|(i, _)| app.host_selected.contains(i)) {
                "Clear selection"
            } else {
                "Select all"
            },
            ButtonKind::Ghost,
            visible.is_empty(),
            cx.listener(|this, _: &ClickEvent, _, cx| this.select_all_visible_hosts(cx)),
        ));

    // Host list
    let list: AnyElement = if concrete_total == 0 {
        let action = theme::button(
            "hosts-empty-reload",
            "Reload config",
            ButtonKind::Primary,
            false,
            cx.listener(|this, _: &ClickEvent, _, cx| this.reload_hosts(cx)),
        );
        theme::panel()
            .overflow_hidden()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px(px(14.))
                    .py(px(10.))
                    .bg(c(SURFACE_2))
                    .border_b_1()
                    .border_color(c(BORDER))
                    .child(section_label("HOST INVENTORY"))
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(c(TEXT_FAINT))
                            .child("0 hosts"),
                    ),
            )
            .child(theme::empty_state(
                "No hosts in ~/.ssh/config",
                app.config_path.display().to_string() + " has no concrete Host blocks yet. Add one (for example “Host prod” with HostName and User), then reload. AegisPQ never invents hosts.",
                Some(action.into_any_element()),
            ))
            .into_any_element()
    } else if visible.is_empty() {
        the_unmatched_state(app, cx).into_any_element()
    } else {
        let mut panel = theme::panel().overflow_hidden().child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(12.))
                .px(px(14.))
                .py(px(8.))
                .bg(c(SURFACE_2))
                .border_b_1()
                .border_color(c(BORDER))
                .child(div().w(px(16.)).flex_none())
                .child(div().flex_1().min_w(px(0.)).child(section_label("ALIAS")))
                .child(
                    div()
                        .w(px(140.))
                        .flex_none()
                        .overflow_hidden()
                        .child(section_label("DESTINATION")),
                )
                .child(
                    div()
                        .w(px(136.))
                        .flex_none()
                        .overflow_hidden()
                        .child(section_label("IDENTITYFILE")),
                )
                .child(
                    div()
                        .w(px(128.))
                        .flex_none()
                        .overflow_hidden()
                        .child(section_label("REACHABILITY")),
                )
                .child(div().w(px(52.)).flex_none()),
        );
        for (idx, host) in &visible {
            panel = panel.child(host_row(*idx, host, app, cx));
        }
        panel.into_any_element()
    };

    // Rotation controls
    let selected_count = app.host_selected.len();
    let can_rotate = selected_count > 0 && !app.host_identity.trim().is_empty();
    let mut rotate_panel = theme::panel()
        .p(px(14.))
        .gap(px(10.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(section_label("ROTATE IDENTITYFILE"))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(theme::badge(
                            format!("{selected_count} selected"),
                            if selected_count > 0 { ACCENT } else { TEXT_MUTED },
                            if selected_count > 0 {
                                ACCENT_TINT
                            } else {
                                NEUTRAL_TINT
                            },
                            if selected_count > 0 {
                                ACCENT_BORDER
                            } else {
                                BORDER
                            },
                        )),
                ),
        )
        .child(
            div()
                .text_size(px(12.))
                .line_height(px(17.))
                .text_color(c(TEXT_MUTED))
                .child("Each selected Host block keeps exactly one IdentityFile set to the path below. Comments, wildcard blocks, and unrelated directives are preserved byte-for-byte. Before writing, the existing config is copied to config.aegispq-backup-<UTC timestamp>."),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .child(theme::input_field(
                            "host-identity",
                            &app.host_identity,
                            "~/.ssh/id_mldsa44_ed25519",
                            app.active_input == Some(InputTarget::HostIdentity),
                            false,
                            true,
                            cx.listener(|this, _: &ClickEvent, window, cx| {
                                this.focus_input(InputTarget::HostIdentity, window, cx)
                            }),
                        )),
                )
                .child(theme::button(
                    "host-rotate",
                    if selected_count == 0 {
                        "Select hosts to rotate".to_owned()
                    } else {
                        format!(
                            "Apply to {selected_count} host{}",
                            if selected_count == 1 { "" } else { "s" }
                        )
                    },
                    ButtonKind::Primary,
                    !can_rotate,
                    cx.listener(|this, _: &ClickEvent, _, cx| this.rotate_selected_hosts(cx)),
                )),
        );
    if let Some(backup) = &app.host_last_backup {
        rotate_panel = rotate_panel.child(ui::notice_banner(
            format!("Last backup written: {backup}"),
            Tone::Success,
        ));
    }
    if !can_rotate {
        rotate_panel = rotate_panel.child(ui::hint(if selected_count == 0 {
            "Tick one or more hosts above to enable rotation."
        } else {
            "Enter the identity path to write into the selected hosts."
        }));
    }

    let wildcard_note: AnyElement = if wildcard_total > 0 {
        ui::hint(format!(
            "{wildcard_total} wildcard or global Host block{} are preserved verbatim and never edited.",
            if wildcard_total == 1 { "" } else { "s" }
        ))
        .into_any_element()
    } else {
        div().into_any_element()
    };

    div()
        .flex()
        .flex_col()
        .gap(px(14.))
        .w_full()
        .child(header)
        .child(config_line)
        .child(load_error)
        .child(filter_panel)
        .child(list)
        .child(wildcard_note)
        .child(rotate_panel)
        .into_any_element()
}

fn the_unmatched_state(app: &AegisApp, cx: &mut Context<AegisApp>) -> Div {
    theme::panel().overflow_hidden().child(theme::empty_state(
        "No hosts match that filter",
        format!(
            "None of the {} hosts in {} match “{}”. Clear the filter to see them all.",
            app.ssh_config.concrete_hosts().count(),
            app.config_path.display(),
            app.host_filter.trim()
        ),
        Some(
            theme::button(
                "hosts-clear-filter",
                "Clear filter",
                ButtonKind::Secondary,
                false,
                cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.host_filter.clear();
                    this.active_input = None;
                    cx.notify();
                }),
            )
            .into_any_element(),
        ),
    ))
}
