//! Root view composition for AegisPQ.

mod audit;
mod chrome;
mod hosts;
mod keys;
mod overlay;
mod vault;

use gpui::prelude::*;
use gpui::{AnyElement, Context, KeyDownEvent, MouseButton, MouseDownEvent, Window, div, px};

use crate::app::{AegisApp, View};
use crate::theme::{self, *};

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
                        .max_w(px(1200.))
                        .p(px(24.))
                        .child(content),
                ),
        )
        .child(chrome::status_bar(app, cx));

    let mut root =
        div()
            .relative()
            .flex()
            .flex_row()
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
            .child(chrome::sidebar(app, cx))
            .child(main_col);

    if app.palette_open {
        root = root.child(overlay::palette_overlay(app, cx));
    } else if let Some(state) = app.migrate.as_ref() {
        root = root.child(overlay::migrate_overlay(state, cx));
    }

    let _ = theme::ACCENT;
    root
}
