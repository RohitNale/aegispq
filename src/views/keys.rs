//! SSH key generator: hybrid PQC, approved stop-gaps, and BIP-39 deterministic keys.

use gpui::prelude::*;
use gpui::{AnyElement, ClickEvent, Context, Div, FontWeight, div, px};

use aegispq_crypto_ssh::{KeyAlgorithm, RiskClass};

use crate::app::{AegisApp, InputTarget, View};
use crate::theme::{self, *};
use crate::ui;

fn algorithm_note(algo: KeyAlgorithm) -> &'static str {
    match algo {
        KeyAlgorithm::MlDsa44Ed25519 => {
            "Composite signature for OpenSSH 10.6+. Balanced performance and the recommended default for new keys."
        }
        KeyAlgorithm::MlDsa87P384 => {
            "Maximum-strength composite with P-384. Larger signatures and slower signing; use for high-assurance or long-lived hosts."
        }
        KeyAlgorithm::Ed25519 => {
            "Fast and compact, but forgeable by a cryptographically relevant quantum computer. Flagged At Risk."
        }
        KeyAlgorithm::EcdsaP384 => {
            "NSA-approved stop-gap with 192-bit classical security. Not quantum-resistant — plan migration to hybrid PQC."
        }
        KeyAlgorithm::Rsa3072 => {
            "Minimum approved RSA size. Slow and classical-only; a temporary bridge at best."
        }
        KeyAlgorithm::Rsa4096 => {
            "Approved stop-gap with a long track record. Still classical-only; hybrid PQC is preferred."
        }
    }
}

fn wrap_words(text: &str, max_chars: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let next_len =
            current.chars().count() + usize::from(!current.is_empty()) + word.chars().count();
        if !current.is_empty() && next_len > max_chars {
            lines.push(std::mem::take(&mut current));
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

fn phrase_box(app: &AegisApp, cx: &mut Context<AegisApp>) -> gpui::Stateful<Div> {
    let active = app.active_input == Some(InputTarget::MnemonicPhrase);
    let mut body = div().flex().flex_col().w_full().gap(px(1.));
    if app.mnemonic_phrase_input.trim().is_empty() {
        body = body.child(div().text_size(px(13.)).text_color(c(TEXT_FAINT)).child(
            "Generate a 24-word phrase, or click “Use my own phrase” and type or paste one.",
        ));
    } else {
        let lines = wrap_words(app.mnemonic_phrase_input.trim(), 58);
        body = body.child(ui::mono_block(&lines, 12., TEXT));
    }
    if active {
        body = body.child(
            div()
                .mt(px(2.))
                .w(px(2.))
                .h(px(15.))
                .rounded(px(1.))
                .bg(c(ACCENT)),
        );
    }
    div()
        .id("mnemonic-phrase-box")
        .flex()
        .w_full()
        .min_h(px(92.))
        .p(px(10.))
        .rounded(px(4.))
        .bg(if active { c(SURFACE_2) } else { c(SURFACE) })
        .border_1()
        .border_color(if active { c(ACCENT) } else { c(BORDER) })
        .cursor_text()
        .hover(|s| s.border_color(c(BORDER_STRONG)))
        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
            this.focus_input(InputTarget::MnemonicPhrase, window, cx);
        }))
        .child(body)
}

fn mnemonic_section(app: &AegisApp, cx: &mut Context<AegisApp>) -> Div {
    let words = app.mnemonic_word_count();
    let word_color = if words == 24 { SUCCESS } else { WARNING };

    let phrase_label_row = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .child(section_label("BIP-39 RECOVERY PHRASE (24 WORDS)"))
        .child(
            div()
                .font_family(FONT_MONO)
                .text_size(px(11.))
                .text_color(c(word_color))
                .child(format!("{words} / 24 words")),
        );

    let actions = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .flex_wrap()
        .child(theme::button(
            "mnemonic-generate",
            "Generate phrase",
            ButtonKind::Secondary,
            false,
            cx.listener(|this, _: &ClickEvent, window, cx| {
                this.generate_recovery_phrase(cx);
                this.focus_input(InputTarget::MnemonicPhrase, window, cx);
            }),
        ))
        .child(theme::button(
            "mnemonic-manual",
            "Use my own phrase",
            ButtonKind::Ghost,
            false,
            cx.listener(|this, _: &ClickEvent, window, cx| this.use_manual_phrase(window, cx)),
        ));

    let mut col = div()
        .flex()
        .flex_col()
        .w_full()
        .gap(px(8.))
        .child(phrase_label_row)
        .child(actions)
        .child(phrase_box(app, cx));

    if app.mnemonic_generated {
        let (a, b) = app.mnemonic_challenge;
        let verified = app.mnemonic_verified;
        let challenge = div()
            .flex()
            .flex_col()
            .w_full()
            .gap(px(8.))
            .pt(px(4.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(section_label(format!("CONFIRM BACKUP — WORDS {} AND {}", a + 1, b + 1)))
                    .when(verified, |el| el.child(theme::badge("Confirmed", SUCCESS, SUCCESS_TINT, SUCCESS_BORDER))),
            )
            .child(ui::hint(
                "Write the phrase down offline. Type the two requested words to prove the backup is legible before deriving a key.",
            ))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(10.))
                    .w_full()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .gap(px(4.))
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(c(TEXT_MUTED))
                                    .child(format!("Word #{}", a + 1)),
                            )
                            .child(theme::input_field(
                                "mnemonic-word-a",
                                &app.mnemonic_challenge_a,
                                "type word",
                                app.active_input == Some(InputTarget::MnemonicChallengeA),
                                false,
                                true,
                                cx.listener(|this, _: &ClickEvent, window, cx| {
                                    this.focus_input(InputTarget::MnemonicChallengeA, window, cx)
                                }),
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .gap(px(4.))
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(c(TEXT_MUTED))
                                    .child(format!("Word #{}", b + 1)),
                            )
                            .child(theme::input_field(
                                "mnemonic-word-b",
                                &app.mnemonic_challenge_b,
                                "type word",
                                app.active_input == Some(InputTarget::MnemonicChallengeB),
                                false,
                                true,
                                cx.listener(|this, _: &ClickEvent, window, cx| {
                                    this.focus_input(InputTarget::MnemonicChallengeB, window, cx)
                                }),
                            )),
                    ),
            );
        col = col.child(challenge);
    }
    col
}

fn result_panel(app: &AegisApp, cx: &mut Context<AegisApp>) -> AnyElement {
    if app.key_generating {
        return theme::panel()
            .p(px(18.))
            .gap(px(8.))
            .child(section_label("KEY GENERATION"))
            .child(
                div()
                    .text_size(px(15.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(c(TEXT))
                    .child("Generating key material…"),
            )
            .child(ui::hint(
                "Randomness comes from the OS CSPRNG. ML-DSA composite keys can take a moment to generate.",
            ))
            .into_any_element();
    }

    let Some(key) = app.generated.as_ref() else {
        return theme::panel()
            .p(px(18.))
            .child(theme::empty_state(
                "Nothing generated yet",
                "Choose an algorithm and file name on the left, then Generate key. Nothing touches disk until you save.",
                None,
            ))
            .into_any_element();
    };

    let encrypted = key.private_key_openssh.contains("ENCRYPTED");
    let preview = crate::app::truncate_middle(key.public_key_openssh.trim(), 142);
    let pub_for_copy = key.public_key_openssh.clone();

    let mut card = theme::panel().p(px(18.)).gap(px(12.)).child(
        div()
            .flex()
            .items_center()
            .justify_between()
            .child(section_label("KEY READY"))
            .child(theme::risk_badge(key.algorithm.posture())),
    );

    card = card
        .child(
            div()
                .text_size(px(15.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(c(TEXT))
                .child(key.algorithm.display_name()),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(section_label("SHA-256 FINGERPRINT"))
                .child(ui::mono_block(
                    &ui::chunked(key.fingerprint.trim_start_matches("SHA256:"), 38),
                    12.,
                    TEXT,
                )),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(section_label("PUBLIC KEY"))
                .child(theme::link_button(
                    "copy-generated-pub",
                    "Copy public key",
                    ACCENT,
                    false,
                    cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.copy_public(&pub_for_copy, "public key", cx);
                    }),
                )),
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
                .child(ui::mono_block(&ui::chunked(&preview, 46), 11., TEXT_MUTED)),
        )
        .child(div().flex().items_center().gap(px(6.)).child(if encrypted {
            theme::tag("Private key encrypted with passphrase")
        } else {
            theme::tag("Private key unencrypted — stored 0600")
        }));

    if key.deterministic {
        card = card.child(ui::notice_banner(
            "Deterministic key derived from your BIP-39 phrase (algorithm + index 0). The same phrase reproduces this exact key on any machine.",
            Tone::Info,
        ));
    }

    if let Some(err) = &app.key_error {
        card = card.child(ui::notice_banner(err.clone(), Tone::Danger));
    }

    if app.generated_saved {
        let dir = app
            .key_generated_dir
            .clone()
            .unwrap_or_else(aegispq_crypto_ssh::audit::ssh_dir);
        let private = dir.join(app.key_name.trim());
        let public = dir.join(format!("{}.pub", app.key_name.trim()));
        card = card
            .child(ui::notice_banner(
                "Saved. Existing files are never overwritten.",
                Tone::Success,
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(section_label("SAVED FILES"))
                    .child(ui::mono_block(
                        &[
                            crate::app::truncate_middle(&private.display().to_string(), 52),
                            crate::app::truncate_middle(&public.display().to_string(), 52),
                        ],
                        11.,
                        TEXT_MUTED,
                    )),
            )
            .child(ui::hint(
                "Bind hosts to this key from SSH Hosts, or set IdentityFile in ~/.ssh/config yourself.",
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(theme::button(
                        "saved-open-hosts",
                        "Open SSH Hosts",
                        ButtonKind::Primary,
                        false,
                        cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.switch_view(View::Hosts, cx)
                        }),
                    ))
                    .child(theme::button(
                        "saved-discard",
                        "Generate another",
                        ButtonKind::Ghost,
                        false,
                        cx.listener(|this, _: &ClickEvent, _, cx| this.discard_generated(cx)),
                    )),
            );
    } else {
        card = card.child(ui::hint(format!(
            "Save writes {} and {}.pub to ~/.ssh. Existing files are never overwritten.",
            app.key_name.trim(),
            app.key_name.trim()
        )));
        card = card.child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(theme::button(
                    "save-generated",
                    "Save key pair to ~/.ssh",
                    ButtonKind::Primary,
                    false,
                    cx.listener(|this, _: &ClickEvent, _, cx| this.save_generated_key(cx)),
                ))
                .child(theme::button(
                    "discard-generated",
                    "Discard",
                    ButtonKind::Ghost,
                    false,
                    cx.listener(|this, _: &ClickEvent, _, cx| this.discard_generated(cx)),
                )),
        );
    }
    card.into_any_element()
}

pub fn view(app: &AegisApp, cx: &mut Context<AegisApp>) -> AnyElement {
    let algorithm = app.current_algorithm();
    let (risk_fg, risk_bg, risk_border) = ui::risk_palette(algorithm.posture());

    let header = ui::page_header(
        "SSH key generator",
        "Create quantum-safe hybrid keys, approved stop-gaps, or deterministic keys reproducible from a 24-word BIP-39 phrase.",
        theme::tag("OpenSSH 10.6+ for hybrid keys"),
    );

    // ── Algorithm picker ──────────────────────────────────────────────────
    let mut chips = div().flex().flex_row().flex_wrap().gap(px(6.)).w_full();
    for (idx, algo) in KeyAlgorithm::ALL.iter().copied().enumerate() {
        chips = chips.child(theme::choice_chip(
            format!("algo-{idx}"),
            algo.short_name(),
            app.key_algo_idx == idx,
            cx.listener(move |this, _: &ClickEvent, _, cx| this.set_key_algorithm(idx, cx)),
        ));
    }

    let algo_block = div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .w_full()
        .child(section_label("ALGORITHM"))
        .child(chips)
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(8.))
                .w_full()
                .child(
                    theme::badge(algorithm.posture().badge(), risk_fg, risk_bg, risk_border)
                        .flex_none(),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .text_size(px(12.))
                        .line_height(px(17.))
                        .text_color(c(TEXT_MUTED))
                        .child(algorithm_note(algorithm)),
                ),
        );

    // ── Key details ───────────────────────────────────────────────────────
    let details = div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .w_full()
        .child(theme::field_group(
            "FILE NAME",
            Some("written to ~/.ssh/<name> and <name>.pub"),
            theme::input_field(
                "key-name",
                &app.key_name,
                "id_mldsa44_ed25519",
                app.active_input == Some(InputTarget::KeyName),
                false,
                true,
                cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.focus_input(InputTarget::KeyName, window, cx)
                }),
            ),
        ))
        .child(theme::field_group(
            "COMMENT",
            Some("embedded in the public key"),
            theme::input_field(
                "key-comment",
                &app.key_comment,
                "you@hostname",
                app.active_input == Some(InputTarget::KeyComment),
                false,
                false,
                cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.focus_input(InputTarget::KeyComment, window, cx)
                }),
            ),
        ))
        .child(theme::field_group(
            "PASSPHRASE (OPTIONAL)",
            Some("encrypts the private key at rest"),
            theme::input_field(
                "key-passphrase",
                &app.key_passphrase,
                "leave empty for an unencrypted key",
                app.active_input == Some(InputTarget::KeyPassphrase),
                true,
                false,
                cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.focus_input(InputTarget::KeyPassphrase, window, cx)
                }),
            ),
        ));

    // ── Deterministic BIP-39 mode ─────────────────────────────────────────
    let toggle_note = if app.key_use_mnemonic {
        "Deterministic derivation is on: the phrase, algorithm, and index feed SHA-256 → ChaCha20 to reproduce the same key."
    } else {
        "Derive a reproducible key from a 24-word BIP-39 recovery phrase. Same phrase + algorithm + index (0) = same key pair."
    };
    let mnemonic_toggle = div().flex().flex_col().gap(px(10.)).w_full().child(
        div()
            .flex()
            .items_start()
            .gap(px(10.))
            .child(ui::checkbox(
                "key-mnemonic-toggle",
                app.key_use_mnemonic,
                cx.listener(|this, _: &ClickEvent, window, cx| {
                    let next = !this.key_use_mnemonic;
                    this.toggle_mnemonic_mode(next, window, cx);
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
                            .child("Derive from BIP-39 recovery phrase"),
                    )
                    .child(
                        div()
                            .text_size(px(11.5))
                            .line_height(px(16.))
                            .text_color(c(TEXT_MUTED))
                            .child(toggle_note),
                    ),
            ),
    );
    let form = theme::panel()
        .p(px(18.))
        .gap(px(14.))
        .child(algo_block)
        .child(div().h(px(1.)).w_full().bg(c(BORDER)))
        .child(details)
        .child(div().h(px(1.)).w_full().bg(c(BORDER)))
        .child(mnemonic_toggle)
        .when(app.key_use_mnemonic, |el| {
            el.child(mnemonic_section(app, cx))
        });

    let blocked_by_backup = app.key_use_mnemonic
        && (app.mnemonic_phrase_input.trim().is_empty()
            || (app.mnemonic_generated && !app.mnemonic_verified));
    let generate_disabled = app.key_generating || blocked_by_backup;

    let mut form = form.child(
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(theme::button(
                        "generate-key",
                        if app.key_generating {
                            "Generating…"
                        } else {
                            "Generate key"
                        },
                        ButtonKind::Primary,
                        generate_disabled,
                        cx.listener(|this, _: &ClickEvent, _, cx| this.generate_key(cx)),
                    ))
                    .child(ui::hint("Uses the OS CSPRNG")),
            )
            .when(blocked_by_backup && !app.key_generating, |el| {
                el.child(ui::hint(if app.mnemonic_phrase_input.trim().is_empty() {
                    "Add or generate a 24-word phrase to enable derivation."
                } else {
                    "Confirm the two requested words above to enable derivation."
                }))
            }),
    );

    if let Some(err) = &app.key_error
        && app.generated.is_none()
    {
        form = form.child(ui::notice_banner(err.clone(), Tone::Danger));
    }

    let left = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w(px(0.))
        .gap(px(14.))
        .child(form);
    let right = div()
        .flex()
        .flex_col()
        .flex_none()
        .w(px(400.))
        .child(result_panel(app, cx));

    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .w_full()
        .child(header)
        .child(
            div()
                .flex()
                .flex_row()
                .items_start()
                .gap(px(18.))
                .w_full()
                .child(left)
                .child(right),
        )
        .into_any_element()
}

/// Kept for tests / callers that want the posture of the selected algorithm.
#[allow(dead_code)]
pub fn selected_is_hybrid(algo: KeyAlgorithm) -> bool {
    matches!(algo.posture(), RiskClass::PostQuantumHybrid)
}
