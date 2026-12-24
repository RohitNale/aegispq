//! Preferences and project information.

use gpui::prelude::*;
use gpui::{ClickEvent, Context, Div, FontWeight, Window, div, img};

use crate::app::{AegisApp, InputTarget, SettingsSection, UpdateStatus};
use crate::theme::{self, Appearance, ButtonKind, *};
use crate::ui::px;

pub fn view(app: &AegisApp, window: &Window, cx: &mut Context<AegisApp>) -> Div {
    let section = app.settings_section;
    let page = match section {
        SettingsSection::General => general_page(app, cx),
        SettingsSection::Appearance => appearance_page(app, window, cx),
        SettingsSection::Security => security_page(),
        SettingsSection::About => about_page(app, cx),
    };

    let mut nav = div().flex().flex_col().gap(px(3.)).w(px(190.)).flex_none();
    for item in SettingsSection::ALL {
        let selected = section == item;
        nav = nav.child(
            div()
                .id(format!("settings-section-{:?}", item))
                .flex()
                .items_center()
                .h(px(34.))
                .px(px(10.))
                .rounded(px(5.))
                .cursor_pointer()
                .when(selected, |el| el.bg(c(SURFACE_2)))
                .hover(|el| el.bg(c(SURFACE)))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.set_settings_section(item, cx)
                }))
                .child(
                    div()
                        .text_size(px(13.))
                        .font_weight(if selected {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(c(if selected { TEXT } else { TEXT_MUTED }))
                        .child(item.label()),
                ),
        );
    }

    div()
        .flex()
        .flex_row()
        .items_stretch()
        .flex_1()
        .gap(px(24.))
        .w_full()
        .min_w(px(0.))
        .min_h_full()
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .w(px(214.))
                .flex_none()
                .pr(px(16.))
                .border_r_1()
                .border_color(c(BORDER))
                .child(
                    div()
                        .text_size(px(11.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(c(TEXT_FAINT))
                        .pb(px(8.))
                        .child("SETTINGS"),
                )
                .child(nav),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(18.))
                .flex_1()
                .min_w(px(0.))
                .max_w(px(880.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(3.))
                        .child(title(section.label()))
                        .child(subtitle(section_description(section))),
                )
                .child(page),
        )
}

fn section_description(section: SettingsSection) -> &'static str {
    match section {
        SettingsSection::General => "Local file locations and application details.",
        SettingsSection::Appearance => "Adjust the theme and interface scale.",
        SettingsSection::Security => "Understand where AegisPQ keeps data and its limits.",
        SettingsSection::About => "Project information and an on-demand release check.",
    }
}

fn settings_panel(heading: &'static str, description: &'static str) -> Div {
    theme::panel().child(
        div()
            .flex()
            .flex_col()
            .gap(px(3.))
            .px(px(16.))
            .py(px(13.))
            .border_b_1()
            .border_color(c(BORDER))
            .child(
                div()
                    .text_size(px(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(c(TEXT))
                    .child(heading),
            )
            .child(
                div()
                    .text_size(px(11.5))
                    .text_color(c(TEXT_MUTED))
                    .child(description),
            ),
    )
}

fn info_row(label: &'static str, description: &'static str, value: String) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.))
        .min_w(px(0.))
        .overflow_hidden()
        .px(px(16.))
        .py(px(12.))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .flex_1()
                .min_w(px(0.))
                .child(div().text_size(px(12.5)).text_color(c(TEXT)).child(label))
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(c(TEXT_FAINT))
                        .child(description),
                ),
        )
        .child(
            div()
                .max_w(px(360.))
                .min_w(px(0.))
                .overflow_hidden()
                .whitespace_nowrap()
                .font_family(FONT_MONO)
                .text_size(px(10.5))
                .text_color(c(TEXT_MUTED))
                .child(value),
        )
}

#[allow(clippy::too_many_arguments)]
fn editable_path_row(
    id_prefix: &'static str,
    label: &'static str,
    description: &'static str,
    value: &str,
    placeholder: &'static str,
    active: bool,
    is_default: bool,
    is_dirty: bool,
    error: Option<&str>,
    on_focus: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
    on_browse: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
    on_save: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
    on_reset: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> Div {
    let mut row = div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .px(px(16.))
        .py(px(12.))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(div().text_size(px(12.5)).text_color(c(TEXT)).child(label))
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(c(TEXT_FAINT))
                        .child(description),
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.))
                .child(div().flex_1().min_w(px(0.)).child(theme::input_field(
                    format!("{id_prefix}-input"),
                    value,
                    placeholder,
                    active,
                    false,
                    true,
                    on_focus,
                )))
                .child(theme::button(
                    format!("{id_prefix}-browse"),
                    "Browse…",
                    ButtonKind::Secondary,
                    false,
                    on_browse,
                ))
                .child(theme::button(
                    format!("{id_prefix}-save"),
                    "Save",
                    ButtonKind::Primary,
                    !is_dirty,
                    on_save,
                ))
                .child(theme::button(
                    format!("{id_prefix}-reset"),
                    "Reset",
                    ButtonKind::Ghost,
                    is_default && !is_dirty,
                    on_reset,
                )),
        );

    if let Some(message) = error {
        row = row.child(
            div()
                .text_size(px(11.))
                .text_color(c(DANGER))
                .child(message.to_owned()),
        );
    }
    row
}

fn general_page(app: &AegisApp, cx: &mut Context<AegisApp>) -> Div {
    let default_config = aegispq_ssh_config::default_config_path();
    let default_vault = crate::preferences::default_vault_path();
    let config_is_default = app.config_path == default_config;
    let vault_is_default = app.vault_path == default_vault;
    let config_dirty = crate::preferences::is_dirty_path(&app.config_path_input, &app.config_path);
    let vault_dirty = crate::preferences::is_dirty_path(&app.vault_path_input, &app.vault_path);

    let panel = settings_panel(
        "Local data locations",
        "These files stay on this device and are not uploaded by AegisPQ.",
    )
    .child(editable_path_row(
        "settings-config-path",
        "SSH configuration",
        "Read and updated only when you use SSH Hosts or key migration.",
        &app.config_path_input,
        "Path to SSH config, e.g. ~/.ssh/config",
        app.active_input == Some(InputTarget::SettingsConfigPath),
        config_is_default,
        config_dirty,
        app.config_path_error.as_deref(),
        cx.listener(|this, _: &ClickEvent, window, cx| {
            this.focus_input(InputTarget::SettingsConfigPath, window, cx)
        }),
        cx.listener(|this, _: &ClickEvent, _, cx| this.browse_config_path(cx)),
        cx.listener(|this, _: &ClickEvent, _, cx| this.save_config_path(cx)),
        cx.listener(|this, _: &ClickEvent, _, cx| this.reset_config_path(cx)),
    ))
    .child(div().h(px(1.)).w_full().bg(c(BORDER)))
    .child(editable_path_row(
        "settings-vault-path",
        "Encrypted vault",
        "Contains vault entries in encrypted form. Changing this locks the active vault and points to the new file without moving it.",
        &app.vault_path_input,
        "Path to encrypted vault file, e.g. ~/.aegispq/vault.aegis",
        app.active_input == Some(InputTarget::SettingsVaultPath),
        vault_is_default,
        vault_dirty,
        app.vault_path_error.as_deref(),
        cx.listener(|this, _: &ClickEvent, window, cx| {
            this.focus_input(InputTarget::SettingsVaultPath, window, cx)
        }),
        cx.listener(|this, _: &ClickEvent, _, cx| this.browse_vault_path(cx)),
        cx.listener(|this, _: &ClickEvent, _, cx| this.save_vault_path(cx)),
        cx.listener(|this, _: &ClickEvent, _, cx| this.reset_vault_path(cx)),
    ))
    .child(div().h(px(1.)).w_full().bg(c(BORDER)))
    .child(info_row(
        "Settings file",
        "Stores appearance, zoom, and custom file path preferences.",
        crate::preferences::preferences_path().display().to_string(),
    ));

    div().flex().flex_col().gap(px(18.)).child(panel).child(
        settings_panel(
            "Keyboard navigation",
            "The command palette provides quick access to common actions.",
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .px(px(16.))
                .py(px(12.))
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(c(TEXT))
                        .child("Open command palette"),
                )
                .child(kbd(crate::app::COMMAND_K)),
        ),
    )
}

fn appearance_page(app: &AegisApp, _window: &Window, cx: &mut Context<AegisApp>) -> Div {
    let mut themes = div().flex().items_center().gap(px(6.)).flex_wrap();
    for mode in Appearance::ALL {
        themes = themes.child(theme::choice_chip(
            format!("appearance-{}", mode.label().to_lowercase()),
            mode.label(),
            app.appearance == mode,
            cx.listener(move |this, _: &ClickEvent, window, cx| {
                this.set_appearance(mode, Some(window), cx)
            }),
        ));
    }

    let zoom_controls = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .child(theme::button(
            "settings-zoom-out",
            "−",
            ButtonKind::Secondary,
            app.zoom_percent <= 80,
            cx.listener(|this, _: &ClickEvent, _, cx| this.adjust_zoom(-10, cx)),
        ))
        .child(
            div()
                .min_w(px(54.))
                .text_size(px(12.))
                .text_color(c(TEXT))
                .text_align(gpui::TextAlign::Center)
                .child(format!("{}%", app.zoom_percent)),
        )
        .child(theme::button(
            "settings-zoom-in",
            "+",
            ButtonKind::Secondary,
            app.zoom_percent >= 160,
            cx.listener(|this, _: &ClickEvent, _, cx| this.adjust_zoom(10, cx)),
        ))
        .child(theme::button(
            "settings-zoom-reset",
            "Reset",
            ButtonKind::Ghost,
            app.zoom_percent == 100,
            cx.listener(|this, _: &ClickEvent, _, cx| this.set_zoom(100, cx)),
        ));

    div()
        .flex()
        .flex_col()
        .gap(px(18.))
        .child(
            settings_panel(
                "Color theme",
                "Choose a fixed palette or follow your operating system.",
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(14.))
                    .px(px(16.))
                    .py(px(13.))
                    .child(
                        div()
                            .text_size(px(12.5))
                            .text_color(c(TEXT))
                            .child("Appearance"),
                    )
                    .child(themes),
            ),
        )
        .child(
            settings_panel(
                "Interface scale",
                "Changes apply immediately and are saved on this device.",
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(14.))
                    .px(px(16.))
                    .py(px(13.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .child(div().text_size(px(12.5)).text_color(c(TEXT)).child("Zoom"))
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(c(TEXT_FAINT))
                                    .child("Available from 80% to 160%"),
                            ),
                    )
                    .child(zoom_controls),
            ),
        )
}

fn security_page() -> Div {
    settings_panel(
        "Local-first by design",
        "AegisPQ has no account, synchronization service, or telemetry.",
    )
    .child(info_row(
        "SSH keys and host configuration",
        "Scanned and changed locally; key and host data are not sent to a server.",
        "This device".to_owned(),
    ))
    .child(div().h(px(1.)).w_full().bg(c(BORDER)))
    .child(info_row(
        "Network activity",
        "Only user-started TCP probes and an explicit GitHub release check.",
        "User initiated".to_owned(),
    ))
    .child(div().h(px(1.)).w_full().bg(c(BORDER)))
    .child(info_row(
        "Vault",
        "Argon2id and XChaCha20-Poly1305; master password recovery is not available.",
        "Encrypted locally".to_owned(),
    ))
    .child(
        div()
            .px(px(16.))
            .py(px(12.))
            .border_t_1()
            .border_color(c(BORDER))
            .text_size(px(11.5))
            .line_height(px(17.))
            .text_color(c(TEXT_MUTED))
            .child(
                "Clipboard clearing is best-effort. AegisPQ has not undergone a formal independent security audit. Read the security model for the full scope and limitations.",
            ),
    )
}

const REPO_URL: &str = env!("CARGO_PKG_REPOSITORY");
const LICENSES_URL: &str = concat!(
    env!("CARGO_PKG_REPOSITORY"),
    "/blob/main/THIRD_PARTY_NOTICES.md"
);

fn inline_link(
    id: &'static str,
    label: &'static str,
    url: &'static str,
    cx: &mut Context<AegisApp>,
) -> gpui::Stateful<Div> {
    div()
        .id(id)
        .text_size(px(11.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(c(ACCENT))
        .cursor_pointer()
        .hover(|el| el.text_color(c(ACCENT_HOVER)).underline())
        .on_click(cx.listener(move |_, _: &ClickEvent, _, cx| cx.open_url(url)))
        .child(label)
}

fn about_page(app: &AegisApp, cx: &mut Context<AegisApp>) -> Div {
    let update = match app.update_status.as_ref() {
        Some(UpdateStatus::Checking) => div()
            .text_size(px(11.5))
            .text_color(c(TEXT_MUTED))
            .child("Contacting GitHub Releases…"),
        Some(UpdateStatus::Complete(release)) => div()
            .text_size(px(11.5))
            .text_color(c(if release.update_available {
                WARNING
            } else {
                SUCCESS
            }))
            .child(if release.update_available {
                format!("Version {} is available.", release.latest_version)
            } else {
                format!("AegisPQ v{} is up to date.", release.current_version)
            }),
        Some(UpdateStatus::Failed(error)) => div()
            .text_size(px(11.5))
            .text_color(c(DANGER))
            .child(format!("Update check failed: {error}")),
        None => div()
            .text_size(px(11.5))
            .text_color(c(TEXT_FAINT))
            .child("Checks the official GitHub release page only when you ask."),
    };

    let checking = matches!(app.update_status, Some(UpdateStatus::Checking));
    let app_info = settings_panel("Product information", "Post-Quantum SSH Defense").child(
        div()
            .flex()
            .items_center()
            .gap(px(16.))
            .px(px(16.))
            .py(px(14.))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .w(px(48.))
                    .h(px(48.))
                    .rounded(px(8.))
                    .bg(tint(ACCENT_TINT))
                    .border_1()
                    .border_color(tint(ACCENT_BORDER))
                    .child(img(crate::assets::logo_image()).w(px(32.)).h(px(32.))),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(px(0.))
                    .gap(px(2.))
                    .child(
                        div()
                            .text_size(px(16.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(c(TEXT))
                            .child("AegisPQ"),
                    )
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(c(TEXT_MUTED))
                            .child("Offline-first SSH key audit, management, and encrypted vault."),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(c(TEXT_FAINT))
                            .child(format!(
                                "Version {} · MIT License",
                                env!("CARGO_PKG_VERSION")
                            )),
                    )
                    .child(
                        div()
                            .pt(px(6.))
                            .text_size(px(11.))
                            .text_color(c(TEXT_FAINT))
                            .child("Copyright (c) 2026 AegisPQ contributors"),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .gap_x(px(8.))
                            .gap_y(px(2.))
                            .child(div().text_size(px(11.)).text_color(c(TEXT_FAINT)).child(
                                "Open-source software under the MIT License, with no warranty.",
                            ))
                            .child(inline_link(
                                "settings-source-code-link",
                                "Source code",
                                REPO_URL,
                                cx,
                            ))
                            .child(inline_link(
                                "settings-licenses-link",
                                "Licenses",
                                LICENSES_URL,
                                cx,
                            )),
                    )
                    .child(div().flex().pt(px(8.)).child(theme::button(
                        "settings-star-github",
                        "Star AegisPQ on GitHub",
                        ButtonKind::Secondary,
                        false,
                        cx.listener(|_, _: &ClickEvent, _, cx| cx.open_url(REPO_URL)),
                    ))),
            ),
    );

    let updates = settings_panel(
        "Updates",
        "No automatic checks or downloads. The request is sent only when you select Check for updates.",
    )
    .child(
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .px(px(16.))
            .py(px(12.))
            .child(update)
            .child(theme::button(
                "settings-check-updates",
                if checking {
                    "Checking…"
                } else {
                    "Check for updates"
                },
                ButtonKind::Secondary,
                checking,
                cx.listener(|this, _: &ClickEvent, _, cx| this.check_for_updates(cx)),
            )),
    );

    div()
        .flex()
        .flex_col()
        .gap(px(18.))
        .child(app_info)
        .child(updates)
}
