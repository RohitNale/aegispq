//! Encrypted secret vault: setup/unlock, categories, entry editor, and the
//! built-in password/passphrase generator.

use gpui::prelude::*;
use gpui::{AnyElement, ClickEvent, Context, Div, FontWeight, IntoElement, div};

use aegispq_vault::{
    EntryCategory, Vault, VaultEntry, crack_time_label, normalize_base32, password_strength,
    totp_code, totp_remaining_seconds,
};
use zeroize::Zeroizing;

use crate::app::{AegisApp, GeneratorMode, InputTarget};
use crate::theme::{self, *};
use crate::ui;
use crate::ui::px;

const PASSWORD_LENGTHS: [usize; 5] = [16, 20, 24, 32, 40];
const PASSPHRASE_WORDS: [usize; 5] = [4, 5, 6, 7, 8];
const SEPARATORS: [(&str, &str); 4] = [("-", "-"), ("space", " "), (".", "."), ("_", "_")];

fn strength_palette(bits: f64) -> (u32, u32, u32) {
    match password_strength(bits) {
        aegispq_vault::generator::Strength::Weak => (DANGER, DANGER_TINT, DANGER_BORDER),
        aegispq_vault::generator::Strength::Fair => (WARNING, WARNING_TINT, WARNING_BORDER),
        aegispq_vault::generator::Strength::Strong => (ACCENT, ACCENT_TINT, ACCENT_BORDER),
        aegispq_vault::generator::Strength::Excellent => (SUCCESS, SUCCESS_TINT, SUCCESS_BORDER),
    }
}

fn timestamp_label(unix: i64) -> String {
    chrono::DateTime::from_timestamp(unix, 0)
        .map(|dt| dt.format("%Y-%m-%d %H:%M UTC").to_string())
        .unwrap_or_else(|| "unknown".to_owned())
}

// ── Locked / setup screen ───────────────────────────────────────────────────

fn locked_view(app: &AegisApp, creating: bool, cx: &mut Context<AegisApp>) -> AnyElement {
    let busy = app.vault_busy;
    let can_submit = !busy && !app.vault_password.is_empty();
    let submit_label = if busy {
        "Working…"
    } else if creating {
        "Create vault"
    } else {
        "Unlock vault"
    };
    let location = app.vault_path.display().to_string();

    let mut panel = theme::panel()
        .w_full()
        .max_w(px(468.))
        .overflow_hidden()
        .p(px(22.))
        .gap(px(14.))
        .child(section_label(if creating {
            "INITIALIZE VAULT"
        } else {
            "VAULT LOCKED"
        }))
        .child(
            div()
                .text_size(px(20.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(c(TEXT))
                .child(if creating {
                    "Create your encrypted vault"
                } else {
                    "Unlock your vault"
                }),
        )
        .child(
            div()
                .text_size(px(12.5))
                .line_height(px(18.))
                .text_color(c(TEXT_MUTED))
                .child(if creating {
                    "Secrets are encrypted with XChaCha20-Poly1305 using a key derived from your master password with Argon2id. Only the ciphertext is written to disk."
                } else {
                    "Enter the master password to derive the vault key in memory. Decrypted secrets are wiped automatically after 5 minutes of inactivity or when you lock."
                }),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(section_label("VAULT FILE"))
                .child(
                    div()
                        .font_family(FONT_MONO)
                        .text_size(px(11.))
                        .text_color(c(TEXT_FAINT))
                        .child(crate::app::truncate_middle(&location, 64)),
                ),
        )
        .child(theme::field_group(
            "MASTER PASSWORD",
            if creating {
                Some("at least 10 characters")
            } else {
                Some("never leaves this machine")
            },
            theme::input_field(
                "vault-master-password",
                &app.vault_password,
                if creating {
                    "Choose a strong master password"
                } else {
                    "Enter master password"
                },
                app.active_input == Some(InputTarget::VaultPassword),
                true,
                false,
                cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.focus_input(InputTarget::VaultPassword, window, cx)
                }),
            ),
        ));

    if creating {
        panel = panel.child(theme::field_group(
            "CONFIRM MASTER PASSWORD",
            Some("type it again"),
            theme::input_field(
                "vault-confirm-password",
                &app.vault_confirm,
                "Repeat the master password",
                app.active_input == Some(InputTarget::VaultConfirm),
                true,
                false,
                cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.focus_input(InputTarget::VaultConfirm, window, cx)
                }),
            ),
        ));
    }

    panel = panel.child(
        div()
            .flex()
            .items_start()
            .gap(px(10.))
            .child(ui::checkbox(
                "vault-remember",
                app.vault_remember,
                cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.toggle_vault_remember(cx);
                }),
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .flex_1()
                    .min_w(px(0.))
                    .child(
                        div()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(c(TEXT))
                            .child("Remember in OS keyring"),
                    )
                    .child(
                        div()
                            .text_size(px(11.5))
                            .line_height(px(16.))
                            .text_color(c(TEXT_MUTED))
                            .child("Stores the master password in Windows Credential Manager, macOS Keychain, or Linux Secret Service. Off by default."),
                    ),
            ),
    );

    if let Some(err) = &app.vault_error {
        panel = panel.child(ui::notice_banner(err.clone(), Tone::Danger));
    }
    if busy {
        panel = panel.child(ui::hint(
            "Deriving the vault key with Argon2id (64 MiB memory, 3 passes)…",
        ));
    }

    let mut actions = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .pt(px(2.))
        .child(theme::button(
            "vault-submit",
            submit_label,
            ButtonKind::Primary,
            !can_submit,
            cx.listener(|this, _: &ClickEvent, _, cx| this.submit_vault(cx)),
        ));
    if !creating {
        actions = actions.child(theme::button(
            "vault-keyring-unlock",
            "Unlock with OS keyring",
            ButtonKind::Secondary,
            busy,
            cx.listener(|this, _: &ClickEvent, _, cx| this.unlock_from_keyring(cx)),
        ));
    }
    panel = panel.child(actions);

    panel = panel.child(ui::hint(if creating {
        "There is no password recovery. If you lose the master password, the vault cannot be decrypted."
    } else {
        "Forgot the password? The vault cannot be recovered without it. You can reset by deleting the vault file while AegisPQ is closed."
    }));

    div()
        .flex()
        .flex_col()
        .gap(px(14.))
        .w_full()
        .child(
            div()
                .flex()
                .justify_center()
                .w_full()
                .pt(px(10.))
                .child(panel),
        )
        .into_any_element()
}

// ── Generator ────────────────────────────────────────────────────────────────

fn generator_panel(app: &AegisApp, cx: &mut Context<AegisApp>) -> Div {
    let bits = app.gen_bits;
    let (strength_fg, strength_bg, strength_border) = strength_palette(bits);
    let strength = password_strength(bits);
    let out_for_copy = Zeroizing::new(app.gen_output.clone());

    let mut panel = theme::panel()
        .p(px(12.))
        .gap(px(10.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(section_label("GENERATOR"))
                .child(theme::tag("CSPRNG")),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .child(theme::choice_chip(
                    "gen-mode-password",
                    "Password",
                    app.generator_mode == GeneratorMode::Password,
                    cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.set_generator_mode(GeneratorMode::Password, cx)
                    }),
                ))
                .child(theme::choice_chip(
                    "gen-mode-passphrase",
                    "Passphrase",
                    app.generator_mode == GeneratorMode::Passphrase,
                    cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.set_generator_mode(GeneratorMode::Passphrase, cx)
                    }),
                )),
        )
        .child(
            div()
                .flex()
                .w_full()
                .p(px(9.))
                .rounded(px(4.))
                .bg(c(BG))
                .border_1()
                .border_color(c(BORDER))
                .child(ui::mono_block(&ui::chunked(&app.gen_output, 26), 12., TEXT)),
        );

    // Controls per generator mode.
    let mut controls = div().flex().flex_col().gap(px(6.)).w_full();
    match app.generator_mode {
        GeneratorMode::Password => {
            let mut len_row = div().flex().items_center().gap(px(3.)).w_full();
            for len in PASSWORD_LENGTHS {
                len_row = len_row.child(theme::choice_chip(
                    format!("gen-len-{len}"),
                    len.to_string(),
                    app.gen_length == len,
                    cx.listener(move |this, _: &ClickEvent, _, cx| this.set_gen_length(len, cx)),
                ));
            }
            controls = controls
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(section_label("LENGTH"))
                        .child(theme::choice_chip(
                            "gen-symbols",
                            if app.gen_symbols {
                                "Symbols on"
                            } else {
                                "Symbols off"
                            },
                            app.gen_symbols,
                            cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_gen_symbols(cx)),
                        )),
                )
                .child(len_row);
        }
        GeneratorMode::Passphrase => {
            let mut word_row = div().flex().items_center().gap(px(3.)).w_full();
            for words in PASSPHRASE_WORDS {
                word_row = word_row.child(theme::choice_chip(
                    format!("gen-words-{words}"),
                    format!("{words}w"),
                    app.gen_words == words,
                    cx.listener(move |this, _: &ClickEvent, _, cx| this.set_gen_words(words, cx)),
                ));
            }
            let mut sep_row = div().flex().items_center().gap(px(3.)).w_full();
            for (label, sep) in SEPARATORS {
                sep_row = sep_row.child(theme::choice_chip(
                    format!("gen-sep-{label}"),
                    label,
                    app.gen_separator == sep,
                    cx.listener(move |this, _: &ClickEvent, _, cx| this.set_gen_separator(sep, cx)),
                ));
            }
            controls = controls
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(section_label("WORDS"))
                        .child(
                            div()
                                .text_size(px(10.5))
                                .text_color(c(TEXT_FAINT))
                                .child("EFF large wordlist"),
                        ),
                )
                .child(word_row)
                .child(section_label("SEPARATOR"))
                .child(sep_row);
        }
    }
    panel = panel.child(controls);

    panel = panel
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(6.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(5.))
                        .child(
                            div()
                                .font_family(FONT_MONO)
                                .text_size(px(11.5))
                                .text_color(c(TEXT))
                                .child(format!("{bits:.0} bits")),
                        )
                        .child(theme::badge(
                            strength.label(),
                            strength_fg,
                            strength_bg,
                            strength_border,
                        )),
                ),
        )
        .child(
            div()
                .text_size(px(11.))
                .line_height(px(15.))
                .text_color(c(TEXT_MUTED))
                .child(format!("Offline crack time: {}", crack_time_label(bits))),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .pt(px(2.))
                .child(theme::button(
                    "gen-regenerate",
                    "Regenerate",
                    ButtonKind::Secondary,
                    false,
                    cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.regenerate_generator();
                        cx.notify();
                    }),
                ))
                .child(theme::link_button(
                    "gen-copy",
                    "Copy",
                    ACCENT,
                    false,
                    cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.copy_secret(&out_for_copy, "generated secret", cx);
                    }),
                ))
                .child(theme::link_button(
                    "gen-use",
                    "Use in entry",
                    TEXT,
                    false,
                    cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.use_generated_in_draft(window, cx);
                    }),
                )),
        );
    panel
}

// ── Entry editor ─────────────────────────────────────────────────────────────

fn entry_editor(
    app: &AegisApp,
    draft: &crate::app::EntryDraft,
    cx: &mut Context<AegisApp>,
) -> AnyElement {
    let is_new = draft.id.is_none();

    let header = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .px(px(14.))
        .py(px(10.))
        .flex_none()
        .bg(c(SURFACE_2))
        .border_b_1()
        .border_color(c(BORDER))
        .child(section_label(if is_new {
            "NEW ENTRY"
        } else {
            "EDIT ENTRY"
        }))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .child(theme::link_button(
                    "editor-cat-prev",
                    "‹",
                    TEXT_MUTED,
                    false,
                    cx.listener(|this, _: &ClickEvent, _, cx| this.cycle_draft_category(false, cx)),
                ))
                .child(theme::badge(
                    draft.category.label(),
                    TEXT,
                    NEUTRAL_TINT,
                    BORDER,
                ))
                .child(theme::link_button(
                    "editor-cat-next",
                    "›",
                    TEXT_MUTED,
                    false,
                    cx.listener(|this, _: &ClickEvent, _, cx| this.cycle_draft_category(true, cx)),
                )),
        );

    let show = app.entry_show_secret;
    let secret_field = div()
        .flex()
        .flex_col()
        .gap(px(5.))
        .w_full()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(section_label("SECRET VALUE"))
                .child(theme::link_button(
                    "editor-toggle-secret",
                    if show { "Hide" } else { "Show" },
                    TEXT_MUTED,
                    false,
                    cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.entry_show_secret = !this.entry_show_secret;
                        cx.notify();
                    }),
                )),
        )
        .child(theme::input_field(
            "entry-secret",
            &draft.secret,
            "Password, token, or recovery code",
            app.active_input == Some(InputTarget::EntrySecret),
            !show,
            true,
            cx.listener(|this, _: &ClickEvent, window, cx| {
                this.focus_input(InputTarget::EntrySecret, window, cx)
            }),
        ));

    let totp_preview: AnyElement = if draft.totp_secret.trim().is_empty() {
        div().into_any_element()
    } else {
        let normalized = Zeroizing::new(normalize_base32(&draft.totp_secret));
        let now = AegisApp::now_unix();
        match totp_code(&normalized, now) {
            Ok(code) => {
                let remaining = totp_remaining_seconds(now);
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .w_full()
                    .px(px(10.))
                    .py(px(8.))
                    .rounded(px(4.))
                    .bg(c(BG))
                    .border_1()
                    .border_color(c(BORDER))
                    .child(
                        div()
                            .font_family(FONT_MONO)
                            .text_size(px(16.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(c(ACCENT))
                            .child(group_code(&code)),
                    )
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(c(TEXT_MUTED))
                            .child(format!("refreshes in {remaining}s")),
                    )
                    .into_any_element()
            }
            Err(_) => ui::notice_banner(
                "That does not look like a Base32 TOTP secret yet.",
                Tone::Warning,
            )
            .into_any_element(),
        }
    };

    let mut body = div()
        .id("entry-editor-body")
        .flex()
        .flex_col()
        .flex_1()
        .min_h(px(0.))
        .gap(px(11.))
        .p(px(14.))
        .overflow_y_scroll()
        .child(theme::field_group(
            "TITLE",
            None,
            theme::input_field(
                "entry-title",
                &draft.title,
                "e.g. GitHub deploy key",
                app.active_input == Some(InputTarget::EntryTitle),
                false,
                false,
                cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.focus_input(InputTarget::EntryTitle, window, cx)
                }),
            ),
        ))
        .child(theme::field_group(
            "USERNAME",
            Some("optional"),
            theme::input_field(
                "entry-username",
                &draft.username,
                "you@example.com",
                app.active_input == Some(InputTarget::EntryUsername),
                false,
                false,
                cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.focus_input(InputTarget::EntryUsername, window, cx)
                }),
            ),
        ))
        .child(secret_field)
        .child(theme::field_group(
            "TOTP SECRET (OPTIONAL)",
            Some("Base32 authenticator seed"),
            theme::input_field(
                "entry-totp",
                &draft.totp_secret,
                "JBSWY3DPEHPK3PXP",
                app.active_input == Some(InputTarget::EntryTotp),
                false,
                true,
                cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.focus_input(InputTarget::EntryTotp, window, cx)
                }),
            ),
        ))
        .child(totp_preview)
        .child(theme::field_group(
            "URL",
            Some("optional"),
            theme::input_field(
                "entry-url",
                &draft.url,
                "https://",
                app.active_input == Some(InputTarget::EntryUrl),
                false,
                false,
                cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.focus_input(InputTarget::EntryUrl, window, cx)
                }),
            ),
        ))
        .child(theme::field_group(
            "NOTES",
            Some("optional, encrypted"),
            theme::input_field(
                "entry-notes",
                &draft.notes,
                "Recovery instructions or hints",
                app.active_input == Some(InputTarget::EntryNotes),
                false,
                false,
                cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.focus_input(InputTarget::EntryNotes, window, cx)
                }),
            ),
        ));

    if let Some(err) = &app.vault_error {
        body = body.child(ui::notice_banner(err.clone(), Tone::Danger));
    }

    body = body.child(
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .pt(px(2.))
            .child(theme::button(
                "entry-save",
                "Save entry",
                ButtonKind::Primary,
                false,
                cx.listener(|this, _: &ClickEvent, _, cx| this.save_entry_draft(cx)),
            ))
            .child(theme::button(
                "entry-cancel",
                "Cancel",
                ButtonKind::Ghost,
                false,
                cx.listener(|this, _: &ClickEvent, _, cx| this.cancel_entry_draft(cx)),
            ))
            .child(ui::hint("Encrypted before touching disk")),
    );

    theme::panel()
        .h_full()
        .overflow_hidden()
        .child(header)
        .child(body)
        .into_any_element()
}

fn group_code(code: &str) -> String {
    ui::chunked(code, 3).join(" ")
}

// ── Entry viewer ─────────────────────────────────────────────────────────────

fn entry_viewer(app: &AegisApp, entry: &VaultEntry, cx: &mut Context<AegisApp>) -> AnyElement {
    let confirming = app.confirm_delete.as_deref() == Some(entry.id.as_str());
    let show = app.entry_show_secret;
    let entry_id = entry.id.clone();
    let now = AegisApp::now_unix();

    let header = div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .px(px(14.))
        .py(px(12.))
        .flex_none()
        .bg(c(SURFACE_2))
        .border_b_1()
        .border_color(c(BORDER))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(section_label("ENTRY"))
                .child(theme::tag(entry.category.tag())),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .text_size(px(16.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(c(TEXT))
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .child(entry.title.clone()),
                )
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap(px(6.))
                        .when(confirming, |el| {
                            el.child(theme::button(
                                "entry-delete-confirm",
                                "Confirm delete",
                                ButtonKind::Danger,
                                false,
                                cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.request_delete_selected(cx)
                                }),
                            ))
                            .child(theme::link_button(
                                "entry-delete-cancel",
                                "Cancel",
                                TEXT_MUTED,
                                false,
                                cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.confirm_delete = None;
                                    cx.notify();
                                }),
                            ))
                        })
                        .when(!confirming, |el| {
                            el.child(theme::link_button(
                                "entry-edit",
                                "Edit",
                                ACCENT,
                                false,
                                cx.listener(|this, _: &ClickEvent, window, cx| {
                                    this.start_edit_entry(window, cx)
                                }),
                            ))
                            .child(theme::link_button(
                                "entry-delete",
                                "Delete",
                                DANGER,
                                false,
                                cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    let _ = &entry_id;
                                    this.request_delete_selected(cx)
                                }),
                            ))
                        }),
                ),
        );

    let mut body = div()
        .id("entry-viewer-body")
        .flex()
        .flex_col()
        .flex_1()
        .min_h(px(0.))
        .gap(px(12.))
        .p(px(14.))
        .overflow_y_scroll();

    if let Some(err) = &app.vault_error {
        body = body.child(ui::notice_banner(err.clone(), Tone::Danger));
    }

    // Username
    let user_value = if entry.username.is_empty() {
        "—".to_owned()
    } else {
        entry.username.clone()
    };
    let user_for_copy = entry.username.clone();
    body = body.child(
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
                    .child(section_label("USERNAME"))
                    .child(theme::link_button(
                        "entry-copy-user",
                        "Copy",
                        TEXT_MUTED,
                        false,
                        cx.listener(move |this, _: &ClickEvent, _, cx| {
                            if !user_for_copy.is_empty() {
                                this.copy_public(&user_for_copy, "username", cx);
                            }
                        }),
                    )),
            )
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(c(if entry.username.is_empty() {
                        TEXT_FAINT
                    } else {
                        TEXT
                    }))
                    .child(user_value),
            ),
    );

    // Secret
    let secret_for_copy = Zeroizing::new(entry.secret.clone());
    let masked = "•".repeat(entry.secret.chars().count().min(40));
    body = body.child(
        div()
            .flex()
            .flex_col()
            .gap(px(5.))
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(6.))
                    .child(section_label(match entry.category {
                        EntryCategory::SshPassphrase => "PASSPHRASE",
                        EntryCategory::LoginPassword => "PASSWORD",
                        EntryCategory::ApiToken => "TOKEN / SECRET",
                        EntryCategory::RecoveryCode => "RECOVERY CODE",
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .child(theme::link_button(
                                "entry-toggle-secret",
                                if show { "Hide" } else { "Reveal" },
                                ACCENT,
                                false,
                                cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.entry_show_secret = !this.entry_show_secret;
                                    cx.notify();
                                }),
                            ))
                            .child(theme::link_button(
                                "entry-copy-secret",
                                "Copy",
                                TEXT_MUTED,
                                false,
                                cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    this.copy_secret(&secret_for_copy, "secret value", cx);
                                }),
                            )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .w_full()
                    .p(px(10.))
                    .rounded(px(4.))
                    .bg(c(BG))
                    .border_1()
                    .border_color(c(BORDER))
                    .when(show, |el| {
                        el.child(ui::mono_block(&ui::chunked(&entry.secret, 42), 12., TEXT))
                    })
                    .when(!show, |el| {
                        el.child(
                            div()
                                .font_family(FONT_MONO)
                                .text_size(px(13.))
                                .line_height(px(18.))
                                .text_color(c(TEXT_MUTED))
                                .child(masked),
                        )
                    }),
            ),
    );

    // TOTP
    if let Some(totp_secret) = entry.totp_secret.as_deref() {
        let normalized = Zeroizing::new(normalize_base32(totp_secret));
        let totp_block: AnyElement = match totp_code(&normalized, now) {
            Ok(code) => {
                let remaining = totp_remaining_seconds(now);
                let elapsed = 30u64.saturating_sub(remaining);
                let code_for_copy = Zeroizing::new(code.clone());
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .w_full()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(section_label("AUTHENTICATOR CODE"))
                            .child(theme::link_button(
                                "entry-copy-totp",
                                "Copy code",
                                ACCENT,
                                false,
                                cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    this.copy_secret(&code_for_copy, "authenticator code", cx);
                                }),
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(10.))
                            .child(
                                div()
                                    .font_family(FONT_MONO)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_size(px(24.))
                                    .line_height(px(28.))
                                    .text_color(c(ACCENT))
                                    .child(group_code(&code)),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .items_end()
                                    .gap(px(3.))
                                    .child(
                                        div()
                                            .font_family(FONT_MONO)
                                            .text_size(px(11.5))
                                            .text_color(c(TEXT_MUTED))
                                            .child(format!("{remaining}s")),
                                    )
                                    .child(
                                        div()
                                            .w(px(88.))
                                            .h(px(3.))
                                            .rounded(px(2.))
                                            .bg(c(SURFACE_3))
                                            .child(
                                                div()
                                                    .h_full()
                                                    .w(px(88. * elapsed as f32 / 30.0))
                                                    .rounded(px(2.))
                                                    .bg(c(ACCENT)),
                                            ),
                                    ),
                            ),
                    )
                    .into_any_element()
            }
            Err(_) => ui::notice_banner(
                "Stored TOTP secret is not valid Base32. Edit the entry to fix it.",
                Tone::Warning,
            )
            .into_any_element(),
        };
        body = body.child(totp_block);
    }

    if !entry.url.is_empty() {
        let url_for_copy = entry.url.clone();
        body = body.child(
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
                        .child(section_label("URL"))
                        .child(theme::link_button(
                            "entry-copy-url",
                            "Copy",
                            TEXT_MUTED,
                            false,
                            cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.copy_public(&url_for_copy, "URL", cx);
                            }),
                        )),
                )
                .child(
                    div()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .text_size(px(12.5))
                        .text_color(c(ACCENT))
                        .child(crate::app::truncate_middle(&entry.url, 72)),
                ),
        );
    }

    if !entry.notes.is_empty() {
        body = body.child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .w_full()
                .min_w(px(0.))
                .child(section_label("NOTES"))
                .child(
                    div()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .text_size(px(12.5))
                        .line_height(px(18.))
                        .text_color(c(TEXT_MUTED))
                        .child(crate::app::truncate_middle(&entry.notes, 400)),
                ),
        );
    }

    body = body.child(
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .when(entry.updated_at > 0, |el| {
                el.child(
                    div()
                        .text_size(px(11.))
                        .text_color(c(TEXT_FAINT))
                        .child(format!("Updated {}", timestamp_label(entry.updated_at))),
                )
            }),
    );

    theme::panel()
        .h_full()
        .overflow_hidden()
        .child(header)
        .child(body)
        .into_any_element()
}

// ── Unlocked workspace ───────────────────────────────────────────────────────

fn unlocked_view(app: &AegisApp, vault: &Vault, cx: &mut Context<AegisApp>) -> AnyElement {
    // Left column: categories + generator
    let mut cat_panel = theme::panel().p(px(8.)).gap(px(2.)).child(
        div()
            .px(px(6.))
            .pt(px(4.))
            .pb(px(4.))
            .child(section_label("CATEGORIES")),
    );
    for (idx, (cat, label, count)) in app.vault_categories().into_iter().enumerate() {
        let selected = app.vault_category == cat;
        cat_panel = cat_panel.child(
            div()
                .id(format!("vault-cat-{idx}"))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(6.))
                .h(px(30.))
                .px(px(8.))
                .rounded(px(4.))
                .cursor_pointer()
                .when(selected, |el| el.bg(tint(ACCENT_TINT)))
                .hover(move |s| s.bg(c(if selected { SURFACE_2 } else { SURFACE })))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.vault_category = cat;
                    this.entry_draft = None;
                    this.confirm_delete = None;
                    this.active_input = None;
                    this.entry_show_secret = false;
                    this.vault_selected = this
                        .filtered_entries()
                        .first()
                        .map(|entry| entry.id.clone());
                    cx.notify();
                }))
                .child(
                    div()
                        .text_size(px(12.5))
                        .font_weight(if selected {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(c(if selected { ACCENT } else { TEXT_MUTED }))
                        .child(label),
                )
                .child(
                    div()
                        .font_family(FONT_MONO)
                        .text_size(px(11.))
                        .text_color(c(if selected { ACCENT } else { TEXT_FAINT }))
                        .child(count.to_string()),
                ),
        );
    }

    let left_col = div()
        .id("vault-left")
        .flex()
        .flex_col()
        .flex_none()
        .w(px(238.))
        .h_full()
        .gap(px(12.))
        .overflow_y_scroll()
        .child(cat_panel)
        .child(generator_panel(app, cx));

    // Middle column: search + entry list
    let entries = app.filtered_entries();
    let search_active = app.active_input == Some(InputTarget::VaultSearch);

    let list_header = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .p(px(10.))
        .flex_none()
        .border_b_1()
        .border_color(c(BORDER))
        .child(div().flex_1().min_w(px(0.)).child(theme::input_field(
            "vault-search",
            &app.vault_search,
            "Search entries…",
            search_active,
            false,
            false,
            cx.listener(|this, _: &ClickEvent, window, cx| {
                this.focus_input(InputTarget::VaultSearch, window, cx)
            }),
        )))
        .child(theme::button(
            "vault-new-entry",
            "New entry",
            ButtonKind::Primary,
            false,
            cx.listener(|this, _: &ClickEvent, window, cx| this.start_new_entry(window, cx)),
        ));

    let mut list_body = div()
        .id("vault-list-body")
        .flex()
        .flex_col()
        .flex_1()
        .min_h(px(0.))
        .overflow_y_scroll();
    if entries.is_empty() {
        let (heading, body) = if app.vault_search.trim().is_empty() {
            (
                "No entries here yet",
                "Create an entry to store a passphrase, login, API token, or recovery code. Everything is encrypted before it is written.",
            )
        } else {
            (
                "No matches",
                "No entry title, username, or URL contains that search. Clear the search to see all entries.",
            )
        };
        list_body = list_body.child(theme::empty_state(heading, body, None));
    } else {
        for (pos, entry) in entries.iter().enumerate() {
            let selected = app.vault_selected.as_deref() == Some(entry.id.as_str());
            let entry_id = entry.id.clone();
            let username = if entry.username.is_empty() {
                "no username".to_owned()
            } else {
                entry.username.clone()
            };
            list_body = list_body.child(
                div()
                    .id(format!("vault-entry-{pos}"))
                    .flex()
                    .flex_col()
                    .flex_none()
                    .gap(px(3.))
                    .px(px(12.))
                    .py(px(9.))
                    .cursor_pointer()
                    .when(pos > 0, |el| el.border_t_1().border_color(c(BORDER)))
                    .when(selected, |el| el.bg(tint(ACCENT_TINT)))
                    .hover(move |s| s.bg(c(SURFACE_2)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.select_entry(&entry_id, cx)
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(8.))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.))
                                    .text_size(px(13.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(c(TEXT))
                                    .whitespace_nowrap()
                                    .overflow_hidden()
                                    .child(entry.title.clone()),
                            )
                            .child(theme::tag(entry.category.tag())),
                    )
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(c(TEXT_MUTED))
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .child(username),
                    ),
            );
        }
    }

    let list_panel = theme::panel()
        .flex_1()
        .min_w(px(0.))
        .h_full()
        .overflow_hidden()
        .child(list_header)
        .child(list_body);

    // Right column: editor or viewer
    let detail: AnyElement = if let Some(draft) = app.entry_draft.as_ref() {
        entry_editor(app, draft, cx)
    } else {
        let selected = app
            .vault_selected
            .as_deref()
            .and_then(|id| vault.entry(id))
            .or_else(|| entries.first().copied());
        match selected {
            Some(entry) => entry_viewer(app, entry, cx),
            None => theme::panel()
                .h_full()
                .p(px(18.))
                .child(theme::empty_state(
                    "Select an entry",
                    "Choose an entry from the list, or create a new one. Decrypted values live in memory only while the vault is unlocked.",
                    None,
                ))
                .into_any_element(),
        }
    };

    let detail_col = div()
        .flex()
        .flex_col()
        .flex_none()
        .w(px(392.))
        .h_full()
        .child(detail);

    div()
        .flex()
        .flex_row()
        .gap(px(14.))
        .w_full()
        .h(px(664.))
        .child(left_col)
        .child(list_panel)
        .child(detail_col)
        .into_any_element()
}

pub fn view(app: &AegisApp, cx: &mut Context<AegisApp>) -> AnyElement {
    let unlocked = app.vault.is_some();
    let creating = !app.vault_path.exists() && app.vault.is_none();

    let mut right = div().flex().items_center().gap(px(8.)).flex_none();
    if unlocked {
        right = right
            .child(ui::hint("Auto-locks after 5 min idle"))
            .child(theme::button(
                "vault-lock",
                "Lock now",
                ButtonKind::Secondary,
                false,
                cx.listener(|this, _: &ClickEvent, _, cx| this.lock_vault(cx)),
            ));
    }

    let header = ui::page_header(
        "Secret vault",
        "Store SSH passphrases, logins, API tokens, and recovery codes under one master password. Argon2id (64 MiB) + XChaCha20-Poly1305; clipboard secrets clear after 30 seconds.",
        right,
    );

    let body: AnyElement = if let Some(vault) = app.vault.as_ref() {
        unlocked_view(app, vault, cx)
    } else {
        locked_view(app, creating, cx)
    };

    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .w_full()
        .child(header)
        .child(body)
        .into_any_element()
}
