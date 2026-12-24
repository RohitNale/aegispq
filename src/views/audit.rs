//! Security audit dashboard: posture metrics, risk mix, and per-key migration.

use gpui::prelude::*;
use gpui::{AnyElement, ClickEvent, Context, Div, IntoElement, Stateful, div};

use aegispq_crypto_ssh::audit::{KeyRecord, RiskClass};

use crate::app::{AegisApp, InputTarget};
use crate::theme::{self, *};
use crate::ui;
use crate::ui::px;

fn legend_item(label: &'static str, count: usize, color: u32) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .child(div().w(px(8.)).h(px(8.)).rounded(px(2.)).bg(c(color)))
        .child(
            div()
                .text_size(px(11.5))
                .text_color(c(TEXT_MUTED))
                .child(label),
        )
        .child(
            div()
                .font_family(FONT_MONO)
                .text_size(px(11.5))
                .text_color(c(TEXT))
                .child(count.to_string()),
        )
}

fn finding_row(pos: usize, key: &KeyRecord, cx: &mut Context<AegisApp>) -> Stateful<Div> {
    let comment = if key.comment.trim().is_empty() {
        "(no comment)".to_owned()
    } else {
        crate::app::truncate_middle(key.comment.trim(), 28)
    };
    let path = crate::app::truncate_middle(&key.path.display().to_string(), 52);
    let mut meta_parts: Vec<String> = vec![key.source.label().to_owned()];
    if let Some(bits) = key.bits {
        meta_parts.push(format!("{bits} bits"));
    }
    meta_parts.push(if key.encrypted {
        "encrypted".to_owned()
    } else {
        "unencrypted".to_owned()
    });
    let meta = meta_parts.join(" · ");

    let action: AnyElement = if key.risk == RiskClass::PostQuantumHybrid {
        div()
            .text_size(px(11.5))
            .text_color(c(TEXT_FAINT))
            .child("No action needed")
            .into_any_element()
    } else {
        let record = key.clone();
        theme::button(
            format!("migrate-{pos}"),
            "Migrate to Hybrid PQC",
            ButtonKind::Primary,
            false,
            cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.quick_migrate(record.clone(), cx);
            }),
        )
        .into_any_element()
    };

    div()
        .id(format!("finding-{pos}"))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(14.))
        .w_full()
        .px(px(16.))
        .py(px(11.))
        .when(pos > 0, |el| el.border_t_1().border_color(c(BORDER)))
        // Key identity
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .gap(px(3.))
                .child(
                    div()
                        .font_family(FONT_MONO)
                        .text_size(px(12.))
                        .text_color(c(TEXT))
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .child(crate::app::short_fingerprint(&key.fingerprint)),
                )
                .child(
                    div()
                        .text_size(px(11.5))
                        .text_color(c(TEXT_FAINT))
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .child(format!("{comment} · {path}")),
                ),
        )
        // Classification
        .child(
            div()
                .flex()
                .flex_col()
                .flex_none()
                .w(px(186.))
                .min_w(px(0.))
                .overflow_hidden()
                .gap(px(4.))
                .items_start()
                .child(theme::risk_badge(key.risk))
                .child(
                    div()
                        .text_size(px(11.5))
                        .text_color(c(TEXT_MUTED))
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .child(format!("{} · {meta}", key.algorithm_label)),
                ),
        )
        // Action
        .child(
            div()
                .flex()
                .flex_none()
                .w(px(156.))
                .justify_end()
                .child(action),
        )
}

pub fn view(app: &AegisApp, cx: &mut Context<AegisApp>) -> AnyElement {
    let report = &app.audit;
    let total = report.total();
    let score = report.posture_score();
    let coverage = report.pqc_coverage_percent();
    let hybrid = report.count(RiskClass::PostQuantumHybrid);
    let interim = report.count(RiskClass::ApprovedInterim);
    let at_risk = report.count(RiskClass::AtRisk);
    let open = interim + at_risk;

    let score_color = if total == 0 {
        TEXT_MUTED
    } else if score >= 80 {
        SUCCESS
    } else if score >= 50 {
        WARNING
    } else {
        DANGER
    };
    let score_detail = if total == 0 {
        "No keys found yet".to_owned()
    } else if at_risk > 0 {
        format!(
            "{at_risk} at-risk key{} drag{} the score down",
            if at_risk == 1 { "" } else { "s" },
            if at_risk == 1 { "s" } else { "" }
        )
    } else if interim > 0 {
        "Stop-gap keys only — no at-risk keys".to_owned()
    } else {
        "Every key is quantum-resistant".to_owned()
    };
    let queue_color = if at_risk > 0 {
        DANGER
    } else if interim > 0 {
        WARNING
    } else {
        SUCCESS
    };
    let queue_detail = if total == 0 {
        "Nothing to migrate".to_owned()
    } else if open == 0 {
        "Every key is hybrid PQC".to_owned()
    } else {
        format!("{at_risk} at risk · {interim} stop-gap")
    };
    let scan_active = app.active_input == Some(InputTarget::ScanDir);
    let scan_empty = app.scan_dir_input.trim().is_empty();

    let header = ui::page_header(
        "Post-quantum readiness audit",
        "Offline scan of private keys, public keys, and authorized_keys. Key material is only parsed locally — never uploaded, never logged.",
        theme::button(
            "audit-rescan",
            "Rescan",
            ButtonKind::Secondary,
            false,
            cx.listener(|this, _: &ClickEvent, _, cx| this.rescan(cx)),
        ),
    );

    // Directory bar
    let scan_panel = theme::panel()
        .flex_row()
        .items_center()
        .gap(px(10.))
        .px(px(14.))
        .py(px(12.))
        .child(div().flex_1().min_w(px(0.)).child(theme::input_field(
            "scan-dir",
            &app.scan_dir_input,
            "Directory to scan, e.g. ~/.ssh",
            scan_active,
            false,
            true,
            cx.listener(|this, _: &ClickEvent, window, cx| {
                this.focus_input(InputTarget::ScanDir, window, cx)
            }),
        )))
        .child(theme::button(
            "audit-scan",
            "Scan directory",
            ButtonKind::Primary,
            scan_empty,
            cx.listener(|this, _: &ClickEvent, _, cx| {
                this.active_input = None;
                this.rescan(cx);
            }),
        ))
        .child(theme::button(
            "audit-default-dir",
            "Use ~/.ssh",
            ButtonKind::Ghost,
            false,
            cx.listener(|this, _: &ClickEvent, _, cx| this.default_scan_dir(cx)),
        ));

    // Metric band: one surface, divided, not four floating cards.
    let metrics = div()
        .flex()
        .flex_row()
        .items_stretch()
        .w_full()
        .bg(c(SURFACE))
        .border_1()
        .border_color(c(BORDER))
        .rounded(px(6.))
        .overflow_hidden()
        .child(ui::metric_tile(
            "POSTURE SCORE",
            score.to_string(),
            "/ 100",
            score_detail,
            score_color,
        ))
        .child(ui::vertical_rule())
        .child(ui::metric_tile(
            "KEYS SCANNED",
            total.to_string(),
            if total == 1 { "key" } else { "keys" },
            if report.errors.is_empty() {
                "No unreadable files".to_owned()
            } else {
                format!(
                    "{} unreadable file{} skipped",
                    report.errors.len(),
                    if report.errors.len() == 1 { "" } else { "s" }
                )
            },
            TEXT,
        ))
        .child(ui::vertical_rule())
        .child(ui::metric_tile(
            "HYBRID PQC COVERAGE",
            coverage.to_string(),
            "%",
            format!(
                "{hybrid} of {total} key{} composite",
                if total == 1 { "" } else { "s" }
            ),
            if coverage == 100 && total > 0 {
                SUCCESS
            } else if coverage == 0 {
                TEXT
            } else {
                WARNING
            },
        ))
        .child(ui::vertical_rule())
        .child(ui::metric_tile(
            "MIGRATION QUEUE",
            open.to_string(),
            if open == 1 { "key" } else { "keys" },
            queue_detail,
            queue_color,
        ));

    // Risk distribution
    let mut bar = div()
        .flex()
        .flex_row()
        .w_full()
        .h(px(8.))
        .rounded(px(4.))
        .overflow_hidden()
        .bg(c(SURFACE_3));
    if total > 0 {
        for (risk, count) in [
            (RiskClass::AtRisk, at_risk),
            (RiskClass::ApprovedInterim, interim),
            (RiskClass::PostQuantumHybrid, hybrid),
        ] {
            if count > 0 {
                let (color, _, _) = ui::risk_palette(risk);
                bar = bar.child(
                    div()
                        .h_full()
                        .flex_grow(count as f32)
                        .flex_basis(px(0.))
                        .bg(c(color)),
                );
            }
        }
    }
    let distribution = theme::panel()
        .gap(px(10.))
        .px(px(16.))
        .py(px(13.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(section_label("RISK DISTRIBUTION"))
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(c(TEXT_FAINT))
                        .child("Hybrid = 100 · Interim = 55 · At risk = 0"),
                ),
        )
        .child(bar)
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(18.))
                .child(legend_item("Hybrid PQC Safe", hybrid, SUCCESS))
                .child(legend_item("Interim Stop-Gap", interim, WARNING))
                .child(legend_item("At Risk", at_risk, DANGER)),
        );

    // Findings
    let mut sorted: Vec<&KeyRecord> = report.keys.iter().collect();
    sorted.sort_by_key(|k| k.risk);

    let findings: AnyElement = if sorted.is_empty() {
        let action = theme::button(
            "audit-empty-generate",
            "Generate a hybrid key",
            ButtonKind::Primary,
            false,
            cx.listener(|this, _: &ClickEvent, _, cx| this.switch_view(crate::app::View::Keys, cx)),
        );
        theme::panel()
            .overflow_hidden()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px(px(16.))
                    .py(px(10.))
                    .bg(c(SURFACE_2))
                    .border_b_1()
                    .border_color(c(BORDER))
                    .child(section_label("KEY INVENTORY"))
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(c(TEXT_FAINT))
                            .child("0 keys"),
                    ),
            )
            .child(theme::empty_state(
                "No SSH keys found",
                format!(
                    "AegisPQ scanned {} and found no private or public keys. Generate a hybrid ML-DSA-44 + Ed25519 key, or point the scan at another directory.",
                    report.scanned_dir.display()
                ),
                Some(action.into_any_element()),
            ))
            .into_any_element()
    } else {
        let mut list = theme::panel().overflow_hidden().child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .px(px(16.))
                .py(px(10.))
                .bg(c(SURFACE_2))
                .border_b_1()
                .border_color(c(BORDER))
                .child(section_label("KEY INVENTORY"))
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(c(TEXT_FAINT))
                        .child(format!(
                            "{total} key{} · sorted by risk",
                            if total == 1 { "" } else { "s" }
                        )),
                ),
        );
        for (pos, key) in sorted.iter().enumerate() {
            list = list.child(finding_row(pos, key, cx));
        }
        list.into_any_element()
    };

    // Skipped files
    let errors: AnyElement = if report.errors.is_empty() {
        div().into_any_element()
    } else {
        let mut col = div().flex().flex_col().gap(px(6.)).w_full();
        for (i, err) in report.errors.iter().take(6).enumerate() {
            col = col.child(ui::notice_banner(
                crate::app::truncate_middle(err, 150),
                Tone::Warning,
            ));
            let _ = i;
        }
        if report.errors.len() > 6 {
            col = col.child(ui::hint(format!(
                "…and {} more unreadable files",
                report.errors.len() - 6
            )));
        }
        col.into_any_element()
    };

    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .w_full()
        .child(header)
        .child(scan_panel)
        .child(metrics)
        .child(distribution)
        .child(findings)
        .child(errors)
        .into_any_element()
}
