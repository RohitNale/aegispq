//! Root view composition for AegisPQ.

mod audit;
mod chrome;
mod hosts;
mod keys;
mod overlay;
mod settings;
mod vault;

use gpui::prelude::*;
use gpui::{AnyElement, Context, KeyDownEvent, MouseButton, MouseDownEvent, Window, div};

use crate::app::{AegisApp, View};
use crate::theme::{self, *};
use crate::ui::px;

pub fn render_app(
    app: &mut AegisApp,
    _window: &mut Window,
    cx: &mut Context<AegisApp>,
) -> impl IntoElement {
    let content: AnyElement = match app.view {
        View::Audit => audit::view(app, cx),
        View::Keys => keys::view(app, cx),
        View::Vault => vault::view(app, cx),
        View::Hosts => hosts::view(app, cx),
        View::Settings => settings::view(app, _window, cx).into_any_element(),
    };

    let main_col = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w(px(0.))
        .h_full()
        .bg(c(BG))
        .child(chrome::topbar(app, cx))
        .child(
            div()
                .id("content-scroll")
                .flex_1()
                .min_h(px(0.))
                .overflow_y_scroll()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .w_full()
                        .min_h_full()
                        .max_w(px(1200.))
                        .p(px(24.))
                        .child(content),
                ),
        )
        .child(chrome::status_bar(app, cx));

    let body = div()
        .relative()
        .flex()
        .flex_row()
        .flex_1()
        .min_h(px(0.))
        .w_full()
        .child(chrome::sidebar(app, cx))
        .child(main_col);

    let mut root =
        div()
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .bg(c(BG))
            .text_color(c(TEXT))
            .font_family(FONT_SANS)
            .track_focus(&app.focus_handle)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                this.on_key_down(event, window, cx)
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _: &MouseDownEvent, window, cx| {
                    // Inputs are hand-rolled; keep keyboard events routed to the
                    // root handler no matter what was clicked.
                    window.focus(&this.focus_handle, cx);
                }),
            )
            .on_action(
                cx.listener(|this, _: &crate::app::MenuOpenPalette, window, cx| {
                    this.execute_palette(crate::app::PaletteAction::OpenPalette, window, cx)
                }),
            )
            .on_action(
                cx.listener(|this, _: &crate::app::MenuCheckUpdates, window, cx| {
                    this.execute_palette(crate::app::PaletteAction::CheckUpdates, window, cx)
                }),
            )
            .on_action(cx.listener(|this, _: &crate::app::MenuZoomIn, window, cx| {
                this.execute_palette(crate::app::PaletteAction::ZoomIn, window, cx)
            }))
            .on_action(
                cx.listener(|this, _: &crate::app::MenuZoomOut, window, cx| {
                    this.execute_palette(crate::app::PaletteAction::ZoomOut, window, cx)
                }),
            )
            .on_action(
                cx.listener(|this, _: &crate::app::MenuResetZoom, window, cx| {
                    this.execute_palette(crate::app::PaletteAction::ResetZoom, window, cx)
                }),
            )
            .on_action(
                cx.listener(|this, _: &crate::app::MenuCloseWindow, window, cx| {
                    this.execute_palette(crate::app::PaletteAction::CloseWindow, window, cx)
                }),
            )
            .on_action(cx.listener(|this, _: &crate::app::MenuQuit, window, cx| {
                this.execute_palette(crate::app::PaletteAction::Quit, window, cx)
            }))
            .on_action(
                cx.listener(|this, _: &crate::app::MenuAppearanceLight, window, cx| {
                    this.execute_palette(crate::app::PaletteAction::ThemeLight, window, cx)
                }),
            )
            .on_action(
                cx.listener(|this, _: &crate::app::MenuAppearanceDark, window, cx| {
                    this.execute_palette(crate::app::PaletteAction::ThemeDark, window, cx)
                }),
            )
            .on_action(
                cx.listener(|this, _: &crate::app::MenuAppearanceSystem, window, cx| {
                    this.execute_palette(crate::app::PaletteAction::ThemeSystem, window, cx)
                }),
            )
            .child(chrome::title_bar(app, cx))
            .child(body);

    if app.palette_open {
        root = root.child(overlay::palette_overlay(app, cx));
    } else if let Some(state) = app.migrate.as_ref() {
        root = root.child(overlay::migrate_overlay(state, cx));
    } else if app.view != View::Settings
        && !app.update_check_in_settings
        && let Some(status) = app.update_status.as_ref()
    {
        root = root.child(overlay::update_overlay(status, cx));
    } else if app.about_open {
        root = root.child(overlay::about_overlay(cx));
    }

    let _ = theme::ACCENT;
    root
}
