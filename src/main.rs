//! AegisPQ — 100% Rust post-quantum SSH key audit, generation, and secret vault.

mod app;
mod theme;
mod ui;
mod views;

use std::borrow::Cow;

use gpui::{
    App, AppContext, Bounds, TaskExt, TitlebarOptions, WindowBounds, WindowOptions, px, size,
};
use gpui_platform::application;

fn load_fonts(cx: &App) {
    let fonts: Vec<Cow<'static, [u8]>> = vec![
        Cow::Borrowed(include_bytes!("../assets/fonts/SourceSans3-Regular.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/fonts/SourceSans3-Semibold.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/fonts/SourceSans3-Bold.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/fonts/JetBrainsMono-Medium.ttf").as_slice()),
        Cow::Borrowed(include_bytes!("../assets/fonts/JetBrainsMono-Bold.ttf").as_slice()),
    ];
    if let Err(err) = cx.text_system().add_fonts(fonts) {
        eprintln!("AegisPQ: failed to load bundled fonts: {err}");
    }
}

fn main() {
    application().run(|cx: &mut App| {
        load_fonts(cx);
        let bounds = Bounds::centered(None, size(px(1320.), px(860.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("AegisPQ — Post-Quantum SSH Defense".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |window, cx| {
                let view = cx.new(app::AegisApp::new);
                let focus = view.read(cx).focus_handle.clone();
                window.focus(&focus, cx);
                view
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
