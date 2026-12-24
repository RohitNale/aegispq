#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! AegisPQ — 100% Rust post-quantum SSH key audit, generation, and secret vault.
#![forbid(unsafe_code)]

mod app;
mod assets;
mod clipboard;
mod input;
mod migration;
mod preferences;
mod theme;
mod ui;
mod updates;
mod views;

use std::backtrace::Backtrace;
use std::borrow::Cow;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::panic::PanicHookInfo;
use std::path::PathBuf;
use std::sync::Arc;

use gpui::{App, AppContext, Bounds, TaskExt, WindowBounds, WindowOptions, px, size};
use gpui_kit::component::TitleBar;
use gpui_platform::application;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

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
        tracing::error!("failed to load bundled fonts: {err}");
    }
}

fn window_icon() -> Option<Arc<image::RgbaImage>> {
    match image::load_from_memory(assets::LOGO_PNG) {
        Ok(image) => Some(Arc::new(image.into_rgba8())),
        Err(error) => {
            tracing::error!("failed to decode bundled window icon: {error}");
            None
        }
    }
}

fn log_directories() -> Vec<PathBuf> {
    let primary = if cfg!(target_os = "windows") {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .map(|path| path.join("AegisPQ").join("logs"))
    } else if cfg!(target_os = "macos") {
        std::env::var_os("HOME")
            .map(PathBuf::from)
            .map(|path| path.join("Library").join("Logs").join("AegisPQ"))
    } else {
        std::env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME")
                    .map(|path| PathBuf::from(path).join(".local").join("state"))
            })
            .map(|path| path.join("aegispq").join("logs"))
    };
    primary
        .into_iter()
        .chain(std::iter::once(
            std::env::temp_dir().join("AegisPQ").join("logs"),
        ))
        .collect()
}

fn initialize_logging() -> Result<(WorkerGuard, PathBuf), Box<dyn std::error::Error>> {
    let mut last_error = None;
    for directory in log_directories() {
        if let Err(error) = fs::create_dir_all(&directory) {
            last_error = Some(Box::new(error) as Box<dyn std::error::Error>);
            continue;
        }
        let appender = match tracing_appender::rolling::RollingFileAppender::builder()
            .rotation(tracing_appender::rolling::Rotation::DAILY)
            .filename_prefix("aegispq")
            .filename_suffix("log")
            .max_log_files(7)
            .build(&directory)
        {
            Ok(appender) => appender,
            Err(error) => {
                last_error = Some(Box::new(error) as Box<dyn std::error::Error>);
                continue;
            }
        };
        let panic_log = directory.join("aegispq-panic.log");
        let (file_writer, guard) = tracing_appender::non_blocking(appender);
        #[cfg(debug_assertions)]
        let result = tracing_subscriber::registry()
            .with(tracing_subscriber::fmt::layer().with_writer(file_writer))
            .with(tracing_subscriber::fmt::layer().with_writer(std::io::stderr))
            .try_init();
        #[cfg(not(debug_assertions))]
        let result = tracing_subscriber::registry()
            .with(tracing_subscriber::fmt::layer().with_writer(file_writer))
            .try_init();

        match result {
            Ok(()) => return Ok((guard, panic_log)),
            Err(error) => return Err(Box::new(error)),
        }
    }
    Err(last_error.unwrap_or_else(|| {
        Box::new(std::io::Error::other(
            "no log directory could be initialized",
        ))
    }))
}

fn install_panic_hook(log_path: PathBuf) {
    std::panic::set_hook(Box::new(move |panic: &PanicHookInfo<'_>| {
        let message = panic
            .payload()
            .downcast_ref::<&str>()
            .copied()
            .or_else(|| panic.payload().downcast_ref::<String>().map(String::as_str))
            .unwrap_or("non-string panic payload");
        let location = panic
            .location()
            .map(|location| location.to_string())
            .unwrap_or_else(|| "unknown location".to_owned());
        let report = format!(
            "AegisPQ panic at {location}: {message}\nBacktrace:\n{}\n",
            Backtrace::force_capture()
        );
        if let Ok(mut log) = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&log_path)
        {
            let _ = log.write_all(report.as_bytes());
            let _ = log.sync_all();
        }
        tracing::error!("{report}");
    }));
}

fn main() {
    let _log_guard = match initialize_logging() {
        Ok((guard, panic_log)) => {
            install_panic_hook(panic_log);
            Some(guard)
        }
        Err(error) => {
            install_panic_hook(std::env::temp_dir().join("aegispq-panic.log"));
            #[cfg(debug_assertions)]
            eprintln!("AegisPQ: failed to initialize file logging: {error}");
            #[cfg(not(debug_assertions))]
            {
                let path = std::env::temp_dir().join("aegispq-logging-error.txt");
                if let Ok(mut log) = OpenOptions::new().create(true).append(true).open(path) {
                    let _ = writeln!(log, "AegisPQ: failed to initialize file logging: {error}");
                }
            }
            None
        }
    };
    application()
        .with_assets(assets::Assets)
        .run(|cx: &mut App| {
            load_fonts(cx);
            gpui_kit::init(cx);
            theme::apply_appearance(app::initial_appearance(), None, cx);
            let bounds = Bounds::centered(None, size(px(1320.), px(860.)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_min_size: Some(size(px(960.), px(640.))),
                    icon: window_icon(),
                    ..TitleBar::window_options()
                },
                |window, cx| {
                    let view = cx.new(app::AegisApp::new);
                    let appearance_view = view.clone();
                    window
                        .observe_window_appearance(move |window, cx| {
                            appearance_view
                                .update(cx, |this, cx| this.sync_system_appearance(window, cx));
                        })
                        .detach();
                    let close_view = view.clone();
                    cx.on_window_closed(move |cx, _window_id| {
                        if cx.windows().is_empty() {
                            close_view.update(cx, |this, cx| this.prepare_for_exit(cx));
                            cx.quit();
                        }
                    })
                    .detach();
                    let focus = view.read(cx).focus_handle.clone();
                    window.focus(&focus, cx);
                    view
                },
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}
