//! Persistent application chrome: sidebar, top bar, status bar.

use gpui::prelude::*;
use gpui::{
    AnyView, App, ClickEvent, Context, Div, FontWeight, Render, SharedString, Window, div, img,
};
use gpui_kit::Anchor;
use gpui_kit::component::IconName as KitIconName;
use gpui_kit::component::TitleBar;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::menu::{DropdownMenu, PopupMenu, PopupMenuItem};

use aegispq_crypto_ssh::audit::RiskClass;

use crate::app::{AegisApp, COMMAND_K, MENU_ACTIONS, PaletteAction, View};
use crate::theme::*;
use crate::ui::icons::{IconName, render_icon};
use crate::ui::px;

fn sidebar_label(view: View) -> &'static str {
    match view {
        View::Audit => "Security Audit",
        View::Keys => "SSH Keys",
        View::Vault => "Secret Vault",
        View::Hosts => "SSH Hosts",
        View::Settings => "Settings",
    }
}

fn sidebar_icon(view: View) -> IconName {
    match view {
        View::Audit => IconName::Audit,
        View::Keys => IconName::Keys,
        View::Vault => IconName::Vault,
        View::Hosts => IconName::Hosts,
        View::Settings => IconName::Settings,
    }
}

fn sidebar_tooltip(view: View) -> &'static str {
    match view {
        View::Audit => "Security Audit (Ctrl/Cmd+1)",
        View::Keys => "SSH Keys (Ctrl/Cmd+2)",
        View::Vault => "Secret Vault (Ctrl/Cmd+3)",
        View::Hosts => "SSH Hosts (Ctrl/Cmd+4)",
        View::Settings => "Settings",
    }
}

struct SidebarTooltip(SharedString);

impl Render for SidebarTooltip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(10.))
            .py(px(6.))
            .rounded(px(4.))
            .bg(c(SURFACE_2))
            .border_1()
            .border_color(c(BORDER))
            .text_size(px(12.))
            .text_color(c(TEXT))
            .child(self.0.clone())
    }
}

fn sidebar_tooltip_view(text: &'static str) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    move |_, cx| cx.new(|_| SidebarTooltip(text.into())).into()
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
    let settings_selected = app.view == View::Settings;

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

    let mut nav = div()
        .flex()
        .flex_col()
        .gap(px(2.))
        .px(px(if app.sidebar_collapsed { 6. } else { 10. }))
        .when(app.sidebar_collapsed, |el| el.items_center());
    for (view, count, count_color) in rows {
        let selected = app.view == view;
        let row = div()
            .id(format!("nav-{}", view.short_label()))
            .flex()
            .flex_row()
            .items_center()
            .gap(px(if app.sidebar_collapsed { 0. } else { 8. }))
            .h(px(36.))
            .px(px(if app.sidebar_collapsed { 0. } else { 8. }))
            .rounded(px(5.))
            .cursor_pointer()
            .text_color(c(if selected { TEXT } else { TEXT_MUTED }))
            .when(selected, |el| el.bg(c(SURFACE_2)))
            .when(app.sidebar_collapsed, |el| el.justify_center())
            .when(app.sidebar_collapsed, |el| el.size(px(36.)))
            .hover(move |s| {
                s.bg(c(if selected { SURFACE_2 } else { SURFACE }))
                    .text_color(c(TEXT))
            })
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.switch_view(view, cx)))
            .when(app.sidebar_collapsed, |el| {
                el.tooltip(sidebar_tooltip_view(sidebar_tooltip(view)))
            })
            .child(
                div()
                    .w(px(if app.sidebar_collapsed { 0. } else { 2. }))
                    .h(px(18.))
                    .rounded(px(1.))
                    .when(selected, |el| el.bg(c(ACCENT))),
            )
            .child(
                render_icon(
                    sidebar_icon(view),
                    px(16.),
                    c(if selected { ACCENT } else { TEXT_MUTED }),
                )
                .when(!selected, |icon| {
                    icon.hover(|style| style.text_color(c(TEXT)))
                }),
            )
            .when(!app.sidebar_collapsed, |el| {
                el.child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_size(px(13.))
                        .font_weight(if selected {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .child(sidebar_label(view)),
                )
            })
            .when(!app.sidebar_collapsed, |el| {
                el.child(
                    div()
                        .font_family(FONT_MONO)
                        .text_size(px(10.))
                        .text_color(c(count_color))
                        .child(count),
                )
            });
        nav = nav.child(row);
    }

    div()
        .flex()
        .flex_col()
        .flex_none()
        .w(px(if app.sidebar_collapsed { 64. } else { 232. }))
        .h_full()
        .bg(c(SIDEBAR))
        .border_r_1()
        .border_color(c(BORDER))
        // Brand
        .child(
            div()
                .flex()
                .items_center()
                .justify_end()
                .when(app.sidebar_collapsed, |el| el.justify_center())
                .h(px(56.))
                .px(px(if app.sidebar_collapsed { 6. } else { 12. }))
                .child(
                    Button::new("sidebar-toggle")
                        .ghost()
                        .compact()
                        .h(px(30.))
                        .icon(if app.sidebar_collapsed {
                            KitIconName::PanelLeftOpen
                        } else {
                            KitIconName::PanelLeftClose
                        })
                        .accessibility_label(if app.sidebar_collapsed {
                            "Expand sidebar"
                        } else {
                            "Collapse sidebar"
                        })
                        .on_click(
                            cx.listener(|this, _: &ClickEvent, _, cx| this.toggle_sidebar(cx)),
                        ),
                ),
        )
        // Navigation
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .when(!app.sidebar_collapsed, |el| {
                    el.child(div().px(px(18.)).child(section_label("WORKSPACE")))
                })
                .child(nav),
        )
        // Bottom context
        .child(div().flex_1())
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .p(px(if app.sidebar_collapsed { 8. } else { 12. }))
                .border_t_1()
                .border_color(c(BORDER))
                .when(app.sidebar_collapsed, |el| el.items_center())
                .when(!app.sidebar_collapsed, |el| {
                    el.child(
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
                                    .child(
                                        "Keys, host config, and vault never leave this machine.",
                                    ),
                            ),
                    )
                })
                .child(
                    div()
                        .id("settings-nav")
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(if app.sidebar_collapsed { 0. } else { 8. }))
                        .h(px(36.))
                        .px(px(if app.sidebar_collapsed { 0. } else { 8. }))
                        .rounded(px(5.))
                        .cursor_pointer()
                        .text_color(c(if settings_selected { TEXT } else { TEXT_MUTED }))
                        .when(settings_selected, |el| el.bg(c(SURFACE_2)))
                        .when(app.sidebar_collapsed, |el| el.justify_center())
                        .when(app.sidebar_collapsed, |el| el.size(px(36.)))
                        .hover(move |s| {
                            s.bg(c(if settings_selected {
                                SURFACE_2
                            } else {
                                SURFACE
                            }))
                            .text_color(c(TEXT))
                        })
                        .when(app.sidebar_collapsed, |el| {
                            el.tooltip(sidebar_tooltip_view("Settings"))
                        })
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.switch_view(View::Settings, cx)
                        }))
                        .child(
                            render_icon(
                                IconName::Settings,
                                px(16.),
                                c(if settings_selected {
                                    ACCENT
                                } else {
                                    TEXT_MUTED
                                }),
                            )
                            .when(!settings_selected, |icon| {
                                icon.hover(|style| style.text_color(c(TEXT)))
                            }),
                        )
                        .when(!app.sidebar_collapsed, |el| {
                            el.child(
                                div()
                                    .flex_1()
                                    .text_size(px(13.))
                                    .font_weight(if settings_selected {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::NORMAL
                                    })
                                    .child("Settings"),
                            )
                        }),
                ),
        )
}

fn menu_item_element(label: &'static str, hint: &'static str) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .w_full()
        .h(px(28.))
        .child(
            div()
                .flex_1()
                .text_size(px(13.))
                .text_color(c(TEXT))
                .child(label),
        )
        .child(kbd(hint))
}

fn add_menu_action(
    menu: PopupMenu,
    action: PaletteAction,
    label: &'static str,
    hint: &'static str,
) -> PopupMenu {
    let action: Box<dyn gpui::Action> = match action {
        PaletteAction::OpenPalette => Box::new(crate::app::MenuOpenPalette),
        PaletteAction::CheckUpdates => Box::new(crate::app::MenuCheckUpdates),
        PaletteAction::ZoomIn => Box::new(crate::app::MenuZoomIn),
        PaletteAction::ZoomOut => Box::new(crate::app::MenuZoomOut),
        PaletteAction::ResetZoom => Box::new(crate::app::MenuResetZoom),
        PaletteAction::CloseWindow => Box::new(crate::app::MenuCloseWindow),
        PaletteAction::Quit => Box::new(crate::app::MenuQuit),
        _ => return menu,
    };
    menu.item(
        PopupMenuItem::element(move |_, _| menu_item_element(label, hint))
            .accessibility_label(label)
            .action(action),
    )
}

fn add_appearance_item(menu: PopupMenu, mode: Appearance, active: Appearance) -> PopupMenu {
    let action: Box<dyn gpui::Action> = match mode {
        Appearance::Light => Box::new(crate::app::MenuAppearanceLight),
        Appearance::Dark => Box::new(crate::app::MenuAppearanceDark),
        Appearance::System => Box::new(crate::app::MenuAppearanceSystem),
    };
    let is_active = mode == active;
    let label = mode.label();
    menu.item(PopupMenuItem::new(label).checked(is_active).action(action))
}

pub fn title_bar(app: &AegisApp, cx: &mut Context<AegisApp>) -> impl IntoElement {
    let focus_handle = app.focus_handle.clone();
    let trigger_focus_handle = app.app_menu_focus_handle.clone();
    let current_appearance = app.appearance;
    let app_entity = cx.entity().downgrade();
    let menu_button = Button::new("application-menu-button")
        .ghost()
        .compact()
        .text_color(c(TEXT))
        .icon(KitIconName::Menu)
        .accessibility_label("Application menu")
        .track_focus(&trigger_focus_handle)
        .dropdown_menu_with_anchor(Anchor::TopLeft, move |mut menu, _, _| {
            menu = menu
                .action_context(focus_handle.clone())
                .accessibility_label("Application menu")
                .label("ACTIONS");
            for (index, action) in MENU_ACTIONS.iter().copied().enumerate() {
                match index {
                    2 => menu = menu.separator().label("DISPLAY"),
                    5 => menu = menu.separator().label("WINDOW"),
                    _ => {}
                }
                if let Some(item) = crate::app::palette_item(action) {
                    menu = add_menu_action(menu, action, item.label, item.hint);
                }
            }
            menu = menu.separator().label("APPEARANCE");
            for mode in Appearance::ALL {
                menu = add_appearance_item(menu, mode, current_appearance);
            }
            menu
        })
        .on_open_change(move |open, _, cx| {
            if *open && let Some(app_entity) = app_entity.upgrade() {
                app_entity.update(cx, |app, cx| {
                    app.palette_open = false;
                    app.active_input = None;
                    cx.notify();
                });
            }
        });

    let center_offset = if cfg!(target_os = "macos") {
        px(0.)
    } else {
        // Offset for 0px left padding vs 102px right window controls so title
        // stays optically centered in the full window.
        px(102.)
    };

    let title_bar = TitleBar::new()
        .bg(c(TOPBAR))
        .text_color(c(TEXT))
        .border_b_1()
        .border_color(c(BORDER));
    let title_bar = if cfg!(target_os = "macos") {
        title_bar
    } else {
        title_bar.pl(px(0.))
    };

    title_bar.child(
        div()
            .relative()
            .flex()
            .items_center()
            .w_full()
            .h_full()
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left_0()
                    .right_0()
                    .pl(center_offset)
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(20.))
                            .h(px(20.))
                            .rounded(px(5.))
                            .bg(tint(ACCENT_TINT))
                            .border_1()
                            .border_color(tint(ACCENT_BORDER))
                            .child(img(crate::assets::logo_image()).w(px(13.)).h(px(13.))),
                    )
                    .child(
                        div()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(c(TEXT))
                            .whitespace_nowrap()
                            .child("AegisPQ"),
                    )
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(c(TEXT_MUTED))
                            .whitespace_nowrap()
                            .child("Post-Quantum SSH Defense"),
                    ),
            )
            .child(div().flex().items_center().child(menu_button)),
    )
}

pub fn topbar(app: &AegisApp, cx: &mut Context<AegisApp>) -> Div {
    div()
        .flex()
        .flex_none()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .min_w(px(0.))
        .overflow_hidden()
        .h(px(52.))
        .px(px(24.))
        .bg(c(TOPBAR))
        .border_b_1()
        .border_color(c(BORDER))
        .child(
            div()
                .flex()
                .items_center()
                .min_w(px(0.))
                .overflow_hidden()
                .gap(px(10.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .gap(px(8.))
                        .child(
                            div()
                                .text_size(px(11.5))
                                .text_color(c(TEXT_FAINT))
                                .whitespace_nowrap()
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
                                .whitespace_nowrap()
                                .overflow_hidden()
                                .child(app.view.label()),
                        ),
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
                .child(kbd(COMMAND_K)),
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
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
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
                        .min_w(px(0.))
                        .text_size(px(11.5))
                        .text_color(c(TEXT_MUTED))
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .child(app.status.text.clone()),
                ),
        )
        .child(right)
}
