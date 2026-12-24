//! Application state and behavior for AegisPQ.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use aegispq_crypto_ssh::audit::ssh_dir;
use aegispq_crypto_ssh::{
    AuditReport, GeneratedKey, KeyAlgorithm, KeyError, KeyRecord, derive_deterministic_key,
    generate_mnemonic, generate_random_key, scan_directory, validate_mnemonic, write_key_pair,
};
use aegispq_ssh_config::{
    ConnectionTest, HostEntry, SshConfig, default_config_path, expand_tilde, test_tcp_connection,
};
use aegispq_vault::generator::password_entropy_bits;
use aegispq_vault::keyring_store;
use aegispq_vault::{
    EntryCategory, KdfParams, Vault, VaultEntry, generate_passphrase, generate_password,
    passphrase_entropy_bits, totp_code,
};
use gpui::prelude::*;
use gpui::{App, ClipboardEntry, ClipboardItem, Context, FocusHandle, KeyDownEvent, Window};
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::clipboard::ClipboardGuard;
use crate::input::printable_char;
use crate::preferences::{self, Preferences, default_vault_path, validate_file_path};
use crate::theme::{Appearance, StatusMessage};

pub use crate::input::InputTarget;
pub use crate::migration::MigrateState;

gpui::actions!(
    application_menu,
    [
        MenuOpenPalette,
        MenuCheckUpdates,
        MenuZoomIn,
        MenuZoomOut,
        MenuResetZoom,
        MenuCloseWindow,
        MenuQuit,
        MenuAppearanceLight,
        MenuAppearanceDark,
        MenuAppearanceSystem
    ]
);

pub const CLIPBOARD_CLEAR_SECS: u64 = 30;
pub const AUTO_LOCK_SECS: u64 = 300;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Audit,
    Keys,
    Vault,
    Hosts,
    Settings,
}

impl View {
    pub const fn label(self) -> &'static str {
        match self {
            View::Audit => "Security Audit",
            View::Keys => "SSH Keys",
            View::Vault => "Password & Secret Vault",
            View::Hosts => "SSH Hosts",
            View::Settings => "Settings",
        }
    }

    pub const fn short_label(self) -> &'static str {
        match self {
            View::Audit => "Audit",
            View::Keys => "Keys",
            View::Vault => "Vault",
            View::Hosts => "Hosts",
            View::Settings => "Settings",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsSection {
    General,
    Appearance,
    Security,
    #[default]
    About,
}

impl SettingsSection {
    pub const ALL: [SettingsSection; 4] = [
        SettingsSection::General,
        SettingsSection::Appearance,
        SettingsSection::Security,
        SettingsSection::About,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            SettingsSection::General => "General",
            SettingsSection::Appearance => "Appearance",
            SettingsSection::Security => "Security & privacy",
            SettingsSection::About => "About & updates",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeneratorMode {
    Password,
    Passphrase,
}

#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct EntryDraft {
    #[zeroize(skip)]
    pub id: Option<String>,
    #[zeroize(skip)]
    pub category: EntryCategory,
    pub title: String,
    pub username: String,
    pub secret: String,
    pub totp_secret: String,
    pub url: String,
    pub notes: String,
    #[zeroize(skip)]
    pub created_at: i64,
}

impl EntryDraft {
    pub fn from_entry(entry: &VaultEntry) -> Self {
        Self {
            id: Some(entry.id.clone()),
            category: entry.category,
            title: entry.title.clone(),
            username: entry.username.clone(),
            secret: entry.secret.clone(),
            totp_secret: entry.totp_secret.clone().unwrap_or_default(),
            url: entry.url.clone(),
            notes: entry.notes.clone(),
            created_at: entry.created_at,
        }
    }

    pub fn new(category: EntryCategory) -> Self {
        Self {
            id: None,
            category,
            title: String::new(),
            username: String::new(),
            secret: String::new(),
            totp_secret: String::new(),
            url: String::new(),
            notes: String::new(),
            created_at: 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaletteAction {
    OpenPalette,
    CheckUpdates,
    ZoomIn,
    ZoomOut,
    ResetZoom,
    CloseWindow,
    GoAudit,
    GoKeys,
    GoVault,
    GoHosts,
    GoSettings,
    ThemeLight,
    ThemeDark,
    ThemeSystem,
    RescanKeys,
    ReloadConfig,
    NewKey,
    LockVault,
    Quit,
}

pub struct PaletteItem {
    pub action: PaletteAction,
    pub label: &'static str,
    pub hint: &'static str,
}

#[cfg(target_os = "macos")]
pub const COMMAND_K: &str = "Cmd+K";
#[cfg(not(target_os = "macos"))]
pub const COMMAND_K: &str = "Ctrl+K";

#[cfg(target_os = "macos")]
const COMMAND_1: &str = "Cmd+1";
#[cfg(not(target_os = "macos"))]
const COMMAND_1: &str = "Ctrl+1";

#[cfg(target_os = "macos")]
const COMMAND_2: &str = "Cmd+2";
#[cfg(not(target_os = "macos"))]
const COMMAND_2: &str = "Ctrl+2";

#[cfg(target_os = "macos")]
const COMMAND_3: &str = "Cmd+3";
#[cfg(not(target_os = "macos"))]
const COMMAND_3: &str = "Ctrl+3";

#[cfg(target_os = "macos")]
const COMMAND_4: &str = "Cmd+4";
#[cfg(not(target_os = "macos"))]
const COMMAND_4: &str = "Ctrl+4";

#[cfg(target_os = "macos")]
const COMMAND_L: &str = "Cmd+L";
#[cfg(not(target_os = "macos"))]
const COMMAND_L: &str = "Ctrl+L";

#[cfg(target_os = "macos")]
const COMMAND_PLUS: &str = "Cmd+=";
#[cfg(not(target_os = "macos"))]
const COMMAND_PLUS: &str = "Ctrl+= / Ctrl++";

#[cfg(target_os = "macos")]
const COMMAND_MINUS: &str = "Cmd+-";
#[cfg(not(target_os = "macos"))]
const COMMAND_MINUS: &str = "Ctrl+-";

#[cfg(target_os = "macos")]
const COMMAND_ZERO: &str = "Cmd+0";
#[cfg(not(target_os = "macos"))]
const COMMAND_ZERO: &str = "Ctrl+0";

#[cfg(target_os = "macos")]
const COMMAND_W: &str = "Cmd+W";
#[cfg(not(target_os = "macos"))]
const COMMAND_W: &str = "Ctrl+W";

#[cfg(target_os = "macos")]
const COMMAND_Q: &str = "Cmd+Q";
#[cfg(not(target_os = "macos"))]
const COMMAND_Q: &str = "Ctrl+Q";

pub const PALETTE_ITEMS: [PaletteItem; 19] = [
    PaletteItem {
        action: PaletteAction::OpenPalette,
        label: "Command palette",
        hint: COMMAND_K,
    },
    PaletteItem {
        action: PaletteAction::CheckUpdates,
        label: "Check for updates",
        hint: "Network request",
    },
    PaletteItem {
        action: PaletteAction::ZoomIn,
        label: "Zoom in",
        hint: COMMAND_PLUS,
    },
    PaletteItem {
        action: PaletteAction::ZoomOut,
        label: "Zoom out",
        hint: COMMAND_MINUS,
    },
    PaletteItem {
        action: PaletteAction::ResetZoom,
        label: "Reset zoom",
        hint: COMMAND_ZERO,
    },
    PaletteItem {
        action: PaletteAction::CloseWindow,
        label: "Close window",
        hint: COMMAND_W,
    },
    PaletteItem {
        action: PaletteAction::GoAudit,
        label: "Go to Security Audit",
        hint: COMMAND_1,
    },
    PaletteItem {
        action: PaletteAction::GoKeys,
        label: "Go to SSH Keys",
        hint: COMMAND_2,
    },
    PaletteItem {
        action: PaletteAction::GoVault,
        label: "Go to Password & Secret Vault",
        hint: COMMAND_3,
    },
    PaletteItem {
        action: PaletteAction::GoHosts,
        label: "Go to SSH Hosts",
        hint: COMMAND_4,
    },
    PaletteItem {
        action: PaletteAction::GoSettings,
        label: "Open Settings",
        hint: "Preferences",
    },
    PaletteItem {
        action: PaletteAction::ThemeLight,
        label: "Appearance: Light",
        hint: "Theme",
    },
    PaletteItem {
        action: PaletteAction::ThemeDark,
        label: "Appearance: Dark",
        hint: "Theme",
    },
    PaletteItem {
        action: PaletteAction::ThemeSystem,
        label: "Appearance: System",
        hint: "Follow OS",
    },
    PaletteItem {
        action: PaletteAction::NewKey,
        label: "Generate a new SSH key",
        hint: "Keys",
    },
    PaletteItem {
        action: PaletteAction::RescanKeys,
        label: "Rescan SSH keys",
        hint: "Refresh audit",
    },
    PaletteItem {
        action: PaletteAction::ReloadConfig,
        label: "Reload SSH config",
        hint: "~/.ssh/config",
    },
    PaletteItem {
        action: PaletteAction::LockVault,
        label: "Lock vault now",
        hint: COMMAND_L,
    },
    PaletteItem {
        action: PaletteAction::Quit,
        label: "Quit AegisPQ",
        hint: COMMAND_Q,
    },
];

pub const MENU_ACTIONS: [PaletteAction; 7] = [
    PaletteAction::OpenPalette,
    PaletteAction::CheckUpdates,
    PaletteAction::ZoomIn,
    PaletteAction::ZoomOut,
    PaletteAction::ResetZoom,
    PaletteAction::CloseWindow,
    PaletteAction::Quit,
];

pub struct AegisApp {
    pub focus_handle: FocusHandle,
    pub app_menu_focus_handle: FocusHandle,
    pub view: View,
    pub sidebar_collapsed: bool,
    pub settings_section: SettingsSection,
    pub config_path_input: String,
    pub config_path_error: Option<String>,
    pub vault_path_input: String,
    pub vault_path_error: Option<String>,

    // Audit
    pub audit: AuditReport,
    pub scan_dir_input: String,
    pub audit_selected: Option<String>, // fingerprint

    // Keys
    pub key_algo_idx: usize,
    pub key_name: String,
    pub key_comment: String,
    pub key_passphrase: String,
    pub key_use_mnemonic: bool,
    pub mnemonic_phrase_input: String,
    pub mnemonic_generated: bool,
    pub mnemonic_challenge: (usize, usize),
    pub mnemonic_challenge_a: String,
    pub mnemonic_challenge_b: String,
    pub mnemonic_verified: bool,
    pub key_generating: bool,
    pub generated: Option<GeneratedKey>,
    pub generated_saved: bool,
    pub key_error: Option<String>,
    pub key_generated_dir: Option<PathBuf>,

    // Vault
    pub vault_path: PathBuf,
    pub vault_exists: bool,
    pub vault: Option<Vault>,
    pub vault_password: String,
    pub vault_confirm: String,
    pub vault_remember: bool,
    pub vault_error: Option<String>,
    pub vault_busy: bool,
    pub vault_search: String,
    pub vault_category: Option<EntryCategory>,
    pub vault_selected: Option<String>,
    pub entry_draft: Option<EntryDraft>,
    pub entry_show_secret: bool,
    pub confirm_delete: Option<String>,
    pub generator_mode: GeneratorMode,
    pub gen_length: usize,
    pub gen_symbols: bool,
    pub gen_words: usize,
    pub gen_separator: String,
    pub gen_output: String,
    pub gen_bits: f64,

    // Hosts
    pub config_path: PathBuf,
    pub ssh_config: SshConfig,
    pub host_selected: Vec<usize>,
    pub host_filter: String,
    pub host_results: HashMap<usize, ConnectionTest>,
    pub host_testing: Option<usize>,
    pub host_identity: String,
    pub host_load_error: Option<String>,
    pub host_last_backup: Option<String>,

    // Modal
    pub migrate: Option<MigrateState>,

    // Command palette
    pub palette_open: bool,
    pub palette_query: String,
    pub palette_selection: usize,
    pub about_open: bool,
    pub update_status: Option<UpdateStatus>,
    pub zoom_percent: u16,
    pub appearance: Appearance,
    pub update_check_in_settings: bool,

    // Global input / status
    pub active_input: Option<InputTarget>,
    pub status: StatusMessage,
    pub last_activity: Instant,
    clipboard: ClipboardGuard,
}

#[derive(Debug, Clone)]
pub enum UpdateStatus {
    Checking,
    Complete(crate::updates::ReleaseCheck),
    Failed(String),
}

pub fn palette_item(action: PaletteAction) -> Option<&'static PaletteItem> {
    PALETTE_ITEMS.iter().find(|item| item.action == action)
}

impl AegisApp {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let default_ssh = ssh_dir();
        let audit = scan_directory(&default_ssh);
        let scan_dir_input = default_ssh.display().to_string();
        let (prefs, mut preference_error) = match preferences::load(&preferences::preferences_path())
        {
            Ok(prefs) => (prefs, None),
            Err(error) => (Preferences::default(), Some(error)),
        };
        let zoom_percent = crate::ui::set_zoom_percent(prefs.zoom_percent);
        let appearance = prefs.appearance;
        let config_path = match prefs.config_path.as_ref() {
            Some(saved) => {
                match validate_file_path(&saved.display().to_string(), "SSH configuration", false) {
                    Ok(path) => path,
                    Err(error) => {
                        if preference_error.is_none() {
                            preference_error = Some(format!(
                                "{error} Falling back to default SSH configuration path."
                            ));
                        }
                        default_config_path()
                    }
                }
            }
            None => default_config_path(),
        };
        let config_path_input = config_path.display().to_string();
        let (ssh_config, host_load_error) = match SshConfig::load(&config_path) {
            Ok(cfg) => (cfg, None),
            Err(e) => (
                SshConfig::parse(""),
                Some(format!("Could not read {}: {e}", config_path.display())),
            ),
        };
        let vault_path = match prefs.vault_path.as_ref() {
            Some(saved) => {
                match validate_file_path(&saved.display().to_string(), "Encrypted vault", false) {
                    Ok(path) => path,
                    Err(error) => {
                        if preference_error.is_none() {
                            preference_error = Some(format!(
                                "{error} Falling back to default encrypted vault path."
                            ));
                        }
                        default_vault_path()
                    }
                }
            }
            None => default_vault_path(),
        };
        let vault_path_input = vault_path.display().to_string();
        let vault_exists = vault_path.exists();
        let user = std::env::var("USERNAME")
            .or_else(|_| std::env::var("USER"))
            .unwrap_or_else(|_| "user".to_owned());
        let host = std::env::var("COMPUTERNAME")
            .or_else(|_| std::env::var("HOSTNAME"))
            .unwrap_or_else(|_| "host".to_owned());

        let audit_total = audit.total();
        let status_message = StatusMessage::info(format!(
            "Offline audit complete — {} key{} in {}",
            audit_total,
            if audit_total == 1 { "" } else { "s" },
            audit.scanned_dir.display()
        ));
        let mut app = Self {
            focus_handle: cx.focus_handle(),
            app_menu_focus_handle: cx.focus_handle(),
            view: View::Audit,
            sidebar_collapsed: false,
            settings_section: SettingsSection::default(),
            config_path_input,
            config_path_error: None,
            vault_path_input,
            vault_path_error: None,
            audit,
            scan_dir_input,
            audit_selected: None,
            key_algo_idx: 0,
            key_name: "id_mldsa44_ed25519".to_owned(),
            key_comment: format!("{user}@{host}"),
            key_passphrase: String::new(),
            key_use_mnemonic: false,
            mnemonic_phrase_input: String::new(),
            mnemonic_generated: false,
            mnemonic_challenge: (6, 17),
            mnemonic_challenge_a: String::new(),
            mnemonic_challenge_b: String::new(),
            mnemonic_verified: false,
            key_generating: false,
            generated: None,
            generated_saved: false,
            key_error: None,
            key_generated_dir: None,
            vault_path,
            vault_exists,
            vault: None,
            vault_password: String::new(),
            vault_confirm: String::new(),
            vault_remember: false,
            vault_error: None,
            vault_busy: false,
            vault_search: String::new(),
            vault_category: None,
            vault_selected: None,
            entry_draft: None,
            entry_show_secret: false,
            confirm_delete: None,
            generator_mode: GeneratorMode::Password,
            gen_length: 24,
            gen_symbols: true,
            gen_words: 6,
            gen_separator: "-".to_owned(),
            gen_output: String::new(),
            gen_bits: 0.0,
            config_path,
            ssh_config,
            host_selected: Vec::new(),
            host_filter: String::new(),
            host_results: HashMap::new(),
            host_testing: None,
            host_identity: "~/.ssh/id_mldsa44_ed25519".to_owned(),
            host_load_error,
            host_last_backup: None,
            migrate: None,
            palette_open: false,
            palette_query: String::new(),
            palette_selection: 0,
            about_open: false,
            update_status: None,
            zoom_percent,
            appearance,
            update_check_in_settings: false,
            active_input: None,
            status: status_message,
            last_activity: Instant::now(),
            clipboard: ClipboardGuard::default(),
        };
        if let Some(error) = preference_error {
            app.status = StatusMessage::warning(error);
        }
        app.regenerate_generator();

        // 1-second housekeeping loop: TOTP refresh, clipboard auto-clear, idle auto-lock.
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                if this.update(cx, |this, cx| this.on_tick(cx)).is_err() {
                    break;
                }
            }
        })
        .detach();
        app
    }

    // ── Clock / ticks ────────────────────────────────────────────────────────
    pub fn now_unix() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }

    fn on_tick(&mut self, cx: &mut Context<Self>) {
        let now = Instant::now();
        if self.vault.is_some()
            && now.duration_since(self.last_activity) >= Duration::from_secs(AUTO_LOCK_SECS)
        {
            self.lock_vault(cx);
            self.status = StatusMessage::warning(
                "Vault locked after 5 minutes of inactivity. Decrypted secrets were wiped.",
            );
            cx.notify();
            return;
        }
        if self.clipboard.is_expired(now) {
            self.clear_clipboard_if_ours(cx);
            self.status = StatusMessage::info("Clipboard cleared automatically.");
        }
        if self.vault.is_some() || self.clipboard.is_armed() {
            cx.notify();
        }
    }

    pub fn clipboard_seconds_left(&self) -> Option<u64> {
        self.clipboard.seconds_left()
    }

    fn copy_to_clipboard(
        &mut self,
        text: &str,
        label: &str,
        clear_after: bool,
        cx: &mut Context<Self>,
    ) {
        cx.write_to_clipboard(ClipboardItem::new_string(text.to_owned()));
        if clear_after {
            let secs = self
                .clipboard
                .arm(text, label, Duration::from_secs(CLIPBOARD_CLEAR_SECS));
            self.status =
                StatusMessage::success(format!("Copied {label}. Clipboard clears in {secs}s."));
        } else {
            self.status = StatusMessage::success(format!("Copied {label}."));
        }
        self.last_activity = Instant::now();
        cx.notify();
    }

    fn clear_clipboard_if_ours(&mut self, cx: &mut Context<Self>) {
        let ours = cx
            .read_from_clipboard()
            .and_then(|item| match item.entries.first() {
                Some(ClipboardEntry::String(s)) => Some(self.clipboard.matches(&s.text)),
                _ => None,
            })
            .unwrap_or(false);
        if ours {
            cx.write_to_clipboard(ClipboardItem::new_string(String::new()));
        }
        self.clipboard.clear();
    }

    pub fn copy_public(&mut self, text: &str, label: &str, cx: &mut Context<Self>) {
        self.copy_to_clipboard(text, label, false, cx);
    }

    pub fn copy_secret(&mut self, text: &str, label: &str, cx: &mut Context<Self>) {
        self.copy_to_clipboard(text, label, true, cx);
    }

    // ── Navigation & palette ────────────────────────────────────────────────
    pub fn switch_view(&mut self, view: View, cx: &mut Context<Self>) {
        if self.view != view {
            self.active_input = None;
            self.palette_open = false;
            self.confirm_delete = None;
            if self.view == View::Settings
                && view != View::Settings
                && self.update_check_in_settings
                && !matches!(self.update_status, Some(UpdateStatus::Checking))
            {
                self.update_status = None;
                self.update_check_in_settings = false;
            }
            self.view = view;
            if view == View::Hosts {
                self.reload_hosts_internal();
            }
        }
        self.last_activity = Instant::now();
        self.view = view;
        cx.notify();
    }

    pub fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.sidebar_collapsed = !self.sidebar_collapsed;
        cx.notify();
    }

    pub fn set_settings_section(&mut self, section: SettingsSection, cx: &mut Context<Self>) {
        self.settings_section = section;
        cx.notify();
    }

    pub fn open_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.migrate = None;
        self.palette_open = true;
        self.palette_query.clear();
        self.palette_selection = 0;
        self.active_input = Some(InputTarget::Palette);
        self.last_activity = Instant::now();
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    pub fn close_palette(&mut self, cx: &mut Context<Self>) {
        self.palette_open = false;
        if self.active_input == Some(InputTarget::Palette) {
            self.active_input = None;
        }
        cx.notify();
    }

    pub fn filtered_palette(&self) -> Vec<&'static PaletteItem> {
        let query = self.palette_query.trim().to_ascii_lowercase();
        PALETTE_ITEMS
            .iter()
            .filter(|item| {
                if query.is_empty() {
                    return true;
                }
                let hay = format!("{} {}", item.label, item.hint).to_ascii_lowercase();
                query.split_whitespace().all(|token| hay.contains(token))
            })
            .collect()
    }

    pub fn execute_palette(
        &mut self,
        action: PaletteAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.palette_open {
            self.close_palette(cx);
        }
        match action {
            PaletteAction::OpenPalette => self.open_palette(window, cx),
            PaletteAction::CheckUpdates => self.check_for_updates(cx),
            PaletteAction::ZoomIn => self.adjust_zoom(10, cx),
            PaletteAction::ZoomOut => self.adjust_zoom(-10, cx),
            PaletteAction::ResetZoom => self.set_zoom(100, cx),
            PaletteAction::CloseWindow => {
                if cx.windows().len() <= 1 {
                    self.prepare_for_exit(cx);
                }
                window.remove_window();
            }
            PaletteAction::GoAudit => self.switch_view(View::Audit, cx),
            PaletteAction::GoKeys => self.switch_view(View::Keys, cx),
            PaletteAction::GoVault => self.switch_view(View::Vault, cx),
            PaletteAction::GoHosts => self.switch_view(View::Hosts, cx),
            PaletteAction::GoSettings => self.switch_view(View::Settings, cx),
            PaletteAction::ThemeLight => self.set_appearance(Appearance::Light, Some(window), cx),
            PaletteAction::ThemeDark => self.set_appearance(Appearance::Dark, Some(window), cx),
            PaletteAction::ThemeSystem => self.set_appearance(Appearance::System, Some(window), cx),
            PaletteAction::NewKey => {
                self.switch_view(View::Keys, cx);
                self.set_key_algorithm(0, cx);
                self.focus_input(InputTarget::KeyName, window, cx);
            }
            PaletteAction::RescanKeys => self.rescan(cx),
            PaletteAction::ReloadConfig => {
                self.reload_hosts_internal();
                cx.notify();
            }
            PaletteAction::LockVault => self.lock_vault(cx),
            PaletteAction::Quit => {
                self.prepare_for_exit(cx);
                cx.quit();
            }
        }
    }

    pub fn close_about(&mut self, cx: &mut Context<Self>) {
        self.about_open = false;
        cx.notify();
    }

    pub fn close_update_status(&mut self, cx: &mut Context<Self>) {
        self.update_status = None;
        cx.notify();
    }

    pub(crate) fn check_for_updates(&mut self, cx: &mut Context<Self>) {
        if matches!(self.update_status, Some(UpdateStatus::Checking)) {
            return;
        }
        let requested_in_settings = self.view == View::Settings;
        self.update_check_in_settings = requested_in_settings;
        self.update_status = Some(UpdateStatus::Checking);
        self.status = StatusMessage::info("Checking the GitHub release page…");
        cx.notify();

        cx.spawn(async move |this, cx| {
            let result = crate::updates::check_latest_release().await;
            let _ = this.update(cx, |this, cx| {
                if requested_in_settings && this.view != View::Settings {
                    this.update_status = None;
                    this.update_check_in_settings = false;
                    cx.notify();
                    return;
                }
                match result {
                    Ok(release) => {
                        this.status = if release.update_available {
                            StatusMessage::success(format!(
                                "AegisPQ v{} is available.",
                                release.latest_version
                            ))
                        } else {
                            StatusMessage::success(format!(
                                "AegisPQ v{} is up to date.",
                                release.current_version
                            ))
                        };
                        this.update_status = Some(UpdateStatus::Complete(release));
                    }
                    Err(error) => {
                        this.status =
                            StatusMessage::danger(format!("Update check failed: {error}"));
                        this.update_status = Some(UpdateStatus::Failed(error));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn adjust_zoom(&mut self, delta: i16, cx: &mut Context<Self>) {
        let percent = (i16::try_from(self.zoom_percent).unwrap_or(100) + delta).clamp(80, 160);
        self.set_zoom(percent as u16, cx);
    }

    fn persist_preferences(&mut self, ok_status: StatusMessage, err_prefix: String) {
        let prefs = preferences::snapshot(
            self.zoom_percent,
            self.appearance,
            &self.config_path,
            &self.vault_path,
        );
        self.status = match preferences::save(&preferences::preferences_path(), &prefs) {
            Ok(()) => ok_status,
            Err(error) => StatusMessage::danger(format!("{err_prefix}: {error}")),
        };
    }

    pub(crate) fn set_zoom(&mut self, percent: u16, cx: &mut Context<Self>) {
        self.zoom_percent = crate::theme::set_zoom_percent(percent);
        self.persist_preferences(
            StatusMessage::info(format!("Zoom set to {}%.", self.zoom_percent)),
            format!(
                "Zoom changed to {}% but could not be saved",
                self.zoom_percent
            ),
        );
        cx.notify();
    }

    pub fn set_appearance(
        &mut self,
        appearance: Appearance,
        window: Option<&Window>,
        cx: &mut Context<Self>,
    ) {
        self.appearance = appearance;
        crate::theme::apply_appearance(appearance, window, cx);
        self.persist_preferences(
            StatusMessage::info(format!("Appearance set to {}.", appearance.label())),
            format!(
                "Appearance changed to {} but could not be saved",
                appearance.label()
            ),
        );
        cx.notify();
    }

    pub fn save_config_path(&mut self, cx: &mut Context<Self>) {
        match validate_file_path(&self.config_path_input, "SSH configuration", true) {
            Ok(path) => {
                self.active_input = None;
                self.apply_config_path(path, false, cx);
            }
            Err(error) => {
                self.config_path_error = Some(error.clone());
                self.status = StatusMessage::danger(error);
                cx.notify();
            }
        }
    }

    pub fn reset_config_path(&mut self, cx: &mut Context<Self>) {
        self.active_input = None;
        self.apply_config_path(default_config_path(), true, cx);
    }

    pub fn browse_config_path(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Select".into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await
                && let Some(path) = paths.into_iter().next()
            {
                let _ = this.update(cx, |this, cx| {
                    this.config_path_input = path.display().to_string();
                    this.config_path_error = None;
                    this.save_config_path(cx);
                });
            }
        })
        .detach();
    }

    fn apply_config_path(&mut self, new_path: PathBuf, is_reset: bool, cx: &mut Context<Self>) {
        self.config_path = new_path;
        self.config_path_input = self.config_path.display().to_string();
        self.config_path_error = None;
        self.reload_hosts_internal();
        let prefix = if is_reset {
            "SSH configuration reset to default:"
        } else {
            "SSH configuration path set to"
        };
        let display = self.config_path.display().to_string();
        self.persist_preferences(
            StatusMessage::success(format!("{prefix} {display}")),
            format!("SSH configuration changed to {display} but could not be saved"),
        );
        cx.notify();
    }

    pub fn save_vault_path(&mut self, cx: &mut Context<Self>) {
        match validate_file_path(&self.vault_path_input, "Encrypted vault", true) {
            Ok(path) => {
                self.active_input = None;
                self.apply_vault_path(path, false, cx);
            }
            Err(error) => {
                self.vault_path_error = Some(error.clone());
                self.status = StatusMessage::danger(error);
                cx.notify();
            }
        }
    }

    pub fn reset_vault_path(&mut self, cx: &mut Context<Self>) {
        self.active_input = None;
        self.apply_vault_path(default_vault_path(), true, cx);
    }

    pub fn browse_vault_path(&mut self, cx: &mut Context<Self>) {
        let dir = self
            .vault_path
            .parent()
            .filter(|p| p.exists())
            .map(Path::to_path_buf)
            .unwrap_or_else(ssh_dir);
        let suggested = self
            .vault_path
            .file_name()
            .and_then(|n| n.to_str())
            .map(str::to_owned);
        let rx = cx.prompt_for_new_path(&dir, suggested.as_deref());
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(path))) = rx.await {
                let _ = this.update(cx, |this, cx| {
                    this.vault_path_input = path.display().to_string();
                    this.vault_path_error = None;
                    this.save_vault_path(cx);
                });
            }
        })
        .detach();
    }

    fn apply_vault_path(&mut self, new_path: PathBuf, is_reset: bool, cx: &mut Context<Self>) {
        if self.vault.is_some() {
            self.lock_vault(cx);
        } else {
            self.reset_vault_ui_state();
        }
        self.vault_path = new_path;
        self.vault_path_input = self.vault_path.display().to_string();
        self.vault_path_error = None;
        self.refresh_vault_exists();
        let state_note = if self.vault_exists {
            "existing vault found"
        } else {
            "no vault file yet — one can be created there"
        };
        let prefix = if is_reset {
            "Encrypted vault reset to default:"
        } else {
            "Encrypted vault path set to"
        };
        let display = self.vault_path.display().to_string();
        self.persist_preferences(
            StatusMessage::success(format!("{prefix} {display} ({state_note}).")),
            format!("Encrypted vault changed to {display} but could not be saved"),
        );
        cx.notify();
    }

    pub fn sync_system_appearance(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.appearance == Appearance::System {
            crate::theme::apply_appearance(Appearance::System, Some(window), cx);
            cx.notify();
        }
    }

    fn reset_vault_ui_state(&mut self) {
        self.entry_draft = None;
        self.vault_selected = None;
        self.confirm_delete = None;
        self.entry_show_secret = false;
        self.vault_search.zeroize();
        self.vault_category = None;
        self.vault_password.zeroize();
        self.vault_confirm.zeroize();
        self.gen_output.zeroize();
        self.gen_bits = 0.0;
        self.vault_error = None;
    }

    fn wipe_ephemeral_secrets(&mut self) {
        if let Some(vault) = self.vault.as_mut() {
            vault.lock();
        }
        self.key_passphrase.zeroize();
        self.vault_password.zeroize();
        self.vault_confirm.zeroize();
        self.mnemonic_phrase_input.zeroize();
        self.mnemonic_challenge_a.zeroize();
        self.mnemonic_challenge_b.zeroize();
        self.gen_output.zeroize();
        self.vault_search.zeroize();
    }

    pub(crate) fn prepare_for_exit(&mut self, cx: &mut Context<Self>) {
        self.lock_vault(cx);
        self.wipe_ephemeral_secrets();
        self.palette_query.zeroize();
        self.generated = None;
        self.mnemonic_generated = false;
        self.mnemonic_verified = false;
        self.active_input = None;
        self.about_open = false;
        self.update_status = None;
        if self.clipboard.has_secret() {
            self.clear_clipboard_if_ours(cx);
        }
    }

    // ── Keyboard handling ────────────────────────────────────────────────────
    pub fn on_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.last_activity = Instant::now();
        let ks = &event.keystroke;
        let key = ks.key.as_str();
        let cmd = ks.modifiers.control || ks.modifiers.platform;
        let alt = ks.modifiers.alt;

        // Global shortcuts.
        if cmd && key.eq_ignore_ascii_case("k") {
            if self.palette_open {
                self.close_palette(cx);
            } else {
                self.open_palette(window, cx);
            }
            return;
        }
        if (alt && key.eq_ignore_ascii_case("m")) || key.eq_ignore_ascii_case("f10") {
            window.focus(&self.app_menu_focus_handle, cx);
            return;
        }
        if cmd {
            let action = match key {
                "=" | "+" => Some(PaletteAction::ZoomIn),
                "-" => Some(PaletteAction::ZoomOut),
                "0" => Some(PaletteAction::ResetZoom),
                "w" | "W" => Some(PaletteAction::CloseWindow),
                "q" | "Q" => Some(PaletteAction::Quit),
                _ => None,
            };
            if let Some(action) = action {
                self.execute_palette(action, window, cx);
                return;
            }
        }
        if cmd && !ks.modifiers.shift {
            match key {
                "1" => {
                    self.migrate = None;
                    self.switch_view(View::Audit, cx);
                    return;
                }
                "2" => {
                    self.migrate = None;
                    self.switch_view(View::Keys, cx);
                    return;
                }
                "3" => {
                    self.migrate = None;
                    self.switch_view(View::Vault, cx);
                    return;
                }
                "4" => {
                    self.migrate = None;
                    self.switch_view(View::Hosts, cx);
                    return;
                }
                "l" | "L" => {
                    self.lock_vault(cx);
                    return;
                }
                "r" | "R" => {
                    self.migrate = None;
                    match self.view {
                        View::Hosts => {
                            self.reload_hosts_internal();
                            self.status = StatusMessage::info("Reloaded ~/.ssh/config");
                            cx.notify();
                        }
                        _ => self.rescan(cx),
                    }
                    return;
                }
                _ => {}
            }
        }

        // Palette navigation.
        if self.palette_open {
            match key {
                "escape" => self.close_palette(cx),
                "enter" => {
                    let items = self.filtered_palette();
                    if let Some(item) =
                        items.get(self.palette_selection.min(items.len().saturating_sub(1)))
                    {
                        let action = item.action;
                        self.execute_palette(action, window, cx);
                    }
                }
                "up" => {
                    let len = self.filtered_palette().len();
                    if len > 0 {
                        self.palette_selection = (self.palette_selection + len - 1) % len;
                    }
                    cx.notify();
                }
                "down" | "tab" => {
                    let len = self.filtered_palette().len();
                    if len > 0 {
                        self.palette_selection = (self.palette_selection + 1) % len;
                    }
                    cx.notify();
                }
                "backspace" => {
                    let _ = self.palette_query.pop();
                    self.palette_selection = 0;
                    cx.notify();
                }
                _ => {
                    if let Some(ch) = printable_char(ks)
                        && self.palette_query.chars().count() < 80
                    {
                        self.palette_query.push(ch);
                        self.palette_selection = 0;
                        cx.notify();
                    }
                }
            }
            return;
        }

        // Migration modal captures Escape.
        if self.migrate.is_some() {
            if key == "escape" {
                self.close_migrate(cx);
            }
            return;
        }

        if self.update_status.is_some() {
            if key == "escape" {
                self.close_update_status(cx);
            }
            return;
        }
        if self.about_open {
            if key == "escape" {
                self.close_about(cx);
            }
            return;
        }
        if key == "escape" {
            if self.confirm_delete.is_some() {
                self.confirm_delete = None;
            } else {
                self.active_input = None;
            }
            cx.notify();
            return;
        }

        let Some(target) = self.active_input else {
            return;
        };

        match key {
            "enter" => {
                self.on_submit_input(target, window, cx);
                cx.notify();
            }
            "backspace" => {
                if self.input_mut(target).is_some_and(|v| v.pop().is_some()) {
                    self.after_input_change(target);
                }
                cx.notify();
            }
            "tab" => {
                if let Some(next) = target.next() {
                    self.focus_input(next, window, cx);
                }
            }
            _ => {
                if let Some(ch) = printable_char(ks)
                    && !cmd
                    && !alt
                {
                    let inserted = match self.input_mut(target) {
                        Some(value) if value.chars().count() < 8192 => {
                            value.push(ch);
                            true
                        }
                        _ => false,
                    };
                    if inserted {
                        self.after_input_change(target);
                    }
                    cx.notify();
                }
            }
        }
    }

    fn after_input_change(&mut self, target: InputTarget) {
        match target {
            InputTarget::MnemonicChallengeA | InputTarget::MnemonicChallengeB => {
                self.refresh_mnemonic_verification();
            }
            _ if target.is_entry_field() => {
                if self.entry_is_editing() {
                    // Any edit clears a pending delete confirmation.
                    self.confirm_delete = None;
                }
            }
            InputTarget::VaultPassword | InputTarget::VaultConfirm => {
                self.vault_error = None;
            }
            InputTarget::SettingsConfigPath => {
                self.config_path_error = None;
            }
            InputTarget::SettingsVaultPath => {
                self.vault_path_error = None;
            }
            InputTarget::MnemonicPhrase => {
                // Typing into a generated phrase switches to manual-phrase mode;
                // an externally supplied phrase only needs BIP-39 checksum validation.
                self.mnemonic_generated = false;
                self.mnemonic_verified = false;
                self.mnemonic_challenge_a.zeroize();
                self.mnemonic_challenge_b.zeroize();
            }
            _ => {}
        }
    }

    fn on_submit_input(
        &mut self,
        target: InputTarget,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match target {
            InputTarget::VaultPassword => {
                if !self.vault_path.exists()
                    && self.vault_confirm.is_empty()
                    && !self.vault_password.is_empty()
                {
                    self.focus_input(InputTarget::VaultConfirm, window, cx);
                } else {
                    self.submit_vault(cx);
                }
            }
            InputTarget::VaultConfirm => self.submit_vault(cx),
            InputTarget::VaultSearch => {}
            InputTarget::ScanDir => {
                self.active_input = None;
                self.rescan(cx);
            }
            InputTarget::SettingsConfigPath => self.save_config_path(cx),
            InputTarget::SettingsVaultPath => self.save_vault_path(cx),
            InputTarget::Palette => self.on_palette_submit(window, cx),
            InputTarget::MnemonicPhrase => {
                if self.mnemonic_generated {
                    self.focus_input(InputTarget::MnemonicChallengeA, window, cx);
                }
            }
            _ => {
                let _ = window;
            }
        }
    }

    /// Clear the generated phrase so the user can paste a phrase they already hold.
    pub fn use_manual_phrase(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.mnemonic_generated = false;
        self.mnemonic_verified = false;
        self.mnemonic_phrase_input.zeroize();
        self.mnemonic_challenge_a.zeroize();
        self.mnemonic_challenge_b.zeroize();
        self.key_error = None;
        self.focus_input(InputTarget::MnemonicPhrase, window, cx);
    }

    fn on_palette_submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let items = self.filtered_palette();
        if let Some(item) = items.get(self.palette_selection.min(items.len().saturating_sub(1))) {
            let action = item.action;
            self.execute_palette(action, window, cx);
        }
    }

    pub fn focus_input(
        &mut self,
        target: InputTarget,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.palette_open = target == InputTarget::Palette;
        self.active_input = Some(target);
        self.last_activity = Instant::now();
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    fn input_mut(&mut self, target: InputTarget) -> Option<&mut String> {
        match target {
            InputTarget::Palette => Some(&mut self.palette_query),
            InputTarget::ScanDir => Some(&mut self.scan_dir_input),
            InputTarget::KeyName => Some(&mut self.key_name),
            InputTarget::KeyComment => Some(&mut self.key_comment),
            InputTarget::KeyPassphrase => Some(&mut self.key_passphrase),
            InputTarget::MnemonicPhrase => Some(&mut self.mnemonic_phrase_input),
            InputTarget::MnemonicChallengeA => Some(&mut self.mnemonic_challenge_a),
            InputTarget::MnemonicChallengeB => Some(&mut self.mnemonic_challenge_b),
            InputTarget::VaultPassword => Some(&mut self.vault_password),
            InputTarget::VaultConfirm => Some(&mut self.vault_confirm),
            InputTarget::VaultSearch => Some(&mut self.vault_search),
            InputTarget::EntryTitle => self.entry_draft.as_mut().map(|d| &mut d.title),
            InputTarget::EntryUsername => self.entry_draft.as_mut().map(|d| &mut d.username),
            InputTarget::EntrySecret => self.entry_draft.as_mut().map(|d| &mut d.secret),
            InputTarget::EntryTotp => self.entry_draft.as_mut().map(|d| &mut d.totp_secret),
            InputTarget::EntryUrl => self.entry_draft.as_mut().map(|d| &mut d.url),
            InputTarget::EntryNotes => self.entry_draft.as_mut().map(|d| &mut d.notes),
            InputTarget::HostFilter => Some(&mut self.host_filter),
            InputTarget::HostIdentity => Some(&mut self.host_identity),
            InputTarget::SettingsConfigPath => Some(&mut self.config_path_input),
            InputTarget::SettingsVaultPath => Some(&mut self.vault_path_input),
        }
    }

    fn entry_is_editing(&self) -> bool {
        self.entry_draft.is_some()
    }

    // ── Audit ───────────────────────────────────────────────────────────────
    pub fn rescan(&mut self, cx: &mut Context<Self>) {
        let path = expand_tilde(self.scan_dir_input.trim());
        let report = scan_directory(&path);
        let total = report.total();
        let errors = report.errors.len();
        self.audit = report;
        self.audit_selected = None;
        self.last_activity = Instant::now();
        self.status = if errors > 0 {
            StatusMessage::warning(format!(
                "Scanned {total} key{} in {} — {errors} file{} could not be parsed",
                if total == 1 { "" } else { "s" },
                path.display(),
                if errors == 1 { "" } else { "s" }
            ))
        } else {
            StatusMessage::info(format!(
                "Scanned {total} key{} in {}",
                if total == 1 { "" } else { "s" },
                path.display()
            ))
        };
        cx.notify();
    }

    pub fn default_scan_dir(&mut self, cx: &mut Context<Self>) {
        self.scan_dir_input = ssh_dir().display().to_string();
        self.rescan(cx);
    }

    // ── Key generation ──────────────────────────────────────────────────────
    pub fn current_algorithm(&self) -> KeyAlgorithm {
        KeyAlgorithm::ALL[self.key_algo_idx.min(KeyAlgorithm::ALL.len() - 1)]
    }

    pub fn suggested_key_name(algo: KeyAlgorithm) -> &'static str {
        match algo {
            KeyAlgorithm::MlDsa44Ed25519 => "id_mldsa44_ed25519",
            KeyAlgorithm::MlDsa87P384 => "id_mldsa87_p384",
            KeyAlgorithm::Ed25519 => "id_ed25519",
            KeyAlgorithm::EcdsaP384 => "id_ecdsa_p384",
            KeyAlgorithm::Rsa3072 => "id_rsa_3072",
            KeyAlgorithm::Rsa4096 => "id_rsa_4096",
        }
    }

    pub fn set_key_algorithm(&mut self, idx: usize, cx: &mut Context<Self>) {
        let idx = idx.min(KeyAlgorithm::ALL.len() - 1);
        let old_default = Self::suggested_key_name(
            KeyAlgorithm::ALL[self.key_algo_idx.min(KeyAlgorithm::ALL.len() - 1)],
        );
        self.key_algo_idx = idx;
        if self.key_name.trim() == old_default {
            self.key_name = Self::suggested_key_name(KeyAlgorithm::ALL[idx]).to_owned();
        }
        cx.notify();
    }

    pub fn toggle_mnemonic_mode(
        &mut self,
        enabled: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.key_use_mnemonic = enabled;
        self.generated = None;
        self.generated_saved = false;
        self.key_error = None;
        if !enabled {
            self.mnemonic_challenge_a.clear();
            self.mnemonic_challenge_b.clear();
        } else {
            self.focus_input(InputTarget::MnemonicPhrase, window, cx);
        }
        cx.notify();
    }

    pub fn generate_recovery_phrase(&mut self, cx: &mut Context<Self>) {
        match generate_mnemonic() {
            Ok(mnemonic) => {
                let mut phrase = zeroize::Zeroizing::new(mnemonic.to_string());
                self.mnemonic_phrase_input = std::mem::take(&mut phrase);
                self.mnemonic_generated = true;
                self.mnemonic_challenge_a.clear();
                self.mnemonic_challenge_b.clear();
                self.mnemonic_verified = false;
                self.key_error = None;
                self.status = StatusMessage::info(
                    "Recovery phrase generated. Confirm the two requested words to enable derivation.",
                );
            }
            Err(e) => {
                self.key_error = Some(e.to_string());
            }
        }
        cx.notify();
    }

    pub fn mnemonic_word_count(&self) -> usize {
        self.mnemonic_phrase_input.split_whitespace().count()
    }

    pub fn refresh_mnemonic_verification(&mut self) {
        if !self.mnemonic_generated {
            self.mnemonic_verified = false;
            return;
        }
        let words: Vec<&str> = self.mnemonic_phrase_input.split_whitespace().collect();
        let (a, b) = self.mnemonic_challenge;
        let ok = words
            .get(a)
            .map(|w| w.eq_ignore_ascii_case(self.mnemonic_challenge_a.trim()))
            .unwrap_or(false)
            && words
                .get(b)
                .map(|w| w.eq_ignore_ascii_case(self.mnemonic_challenge_b.trim()))
                .unwrap_or(false);
        self.mnemonic_verified = ok;
    }

    pub fn generate_key(&mut self, cx: &mut Context<Self>) {
        if self.key_generating {
            return;
        }
        let algorithm = self.current_algorithm();
        let comment = self.key_comment.trim().to_owned();
        let use_mnemonic = self.key_use_mnemonic;
        if let Err(e) = aegispq_crypto_ssh::keygen::validate_key_name(self.key_name.trim()) {
            self.key_error = Some(format!("File name: {e}"));
            cx.notify();
            return;
        }
        let passphrase = if self.key_passphrase.is_empty() {
            None
        } else {
            Some(zeroize::Zeroizing::new(self.key_passphrase.clone()))
        };
        let phrase = zeroize::Zeroizing::new(self.mnemonic_phrase_input.trim().to_owned());
        if use_mnemonic {
            if phrase.is_empty() {
                self.key_error =
                    Some("Enter or generate a 24-word BIP-39 recovery phrase first.".into());
                cx.notify();
                return;
            }
            if self.mnemonic_generated && phrase.as_str() == self.mnemonic_phrase_input.trim() {
                self.refresh_mnemonic_verification();
                if !self.mnemonic_verified {
                    self.key_error = Some(
                        "Confirm the two requested recovery words before deriving the key.".into(),
                    );
                    cx.notify();
                    return;
                }
            } else if let Err(e) = validate_mnemonic(phrase.as_str()) {
                self.key_error = Some(format!("Recovery phrase is invalid: {e}"));
                cx.notify();
                return;
            }
        }
        self.key_error = None;
        self.key_generating = true;
        self.active_input = None;
        self.generated_saved = false;
        self.last_activity = Instant::now();
        cx.notify();

        let phrase_zeroized = phrase;
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    let passphrase = passphrase.as_ref().map(|p| p.as_str());
                    if use_mnemonic {
                        derive_deterministic_key(
                            phrase_zeroized.as_str(),
                            "",
                            algorithm,
                            0,
                            &comment,
                            passphrase,
                        )
                    } else {
                        generate_random_key(algorithm, &comment, passphrase)
                    }
                })
                .await;
            this.update(cx, |this, cx| {
                this.key_generating = false;
                this.key_passphrase.zeroize();
                match result {
                    Ok(key) => {
                        this.status = StatusMessage::success(format!(
                            "Generated {} key ({})",
                            key.algorithm.short_name(),
                            short_fingerprint(&key.fingerprint)
                        ));
                        this.generated = Some(key);
                        this.generated_saved = false;
                    }
                    Err(e) => {
                        this.key_error = Some(e.to_string());
                        this.status = StatusMessage::danger("Key generation failed.");
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub fn save_generated_key(&mut self, cx: &mut Context<Self>) {
        let Some(key) = self.generated.as_ref() else {
            return;
        };
        let dir = ssh_dir();
        let name = self.key_name.trim().to_owned();
        match write_key_pair(&dir, &name, key, false) {
            Ok(paths) => {
                self.generated_saved = true;
                self.key_generated_dir = Some(dir.clone());
                self.key_error = None;
                self.rescan(cx);
                self.status = StatusMessage::success(format!(
                    "Saved {} and {}. Set IdentityFile in Hosts to activate it.",
                    paths.private.display(),
                    paths
                        .public
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                ));
            }
            Err(KeyError::AlreadyExists(p)) => {
                self.key_error = Some(format!(
                    "A key already exists at {p}. Choose another file name to avoid overwriting it."
                ));
            }
            Err(e) => {
                self.key_error = Some(format!("Could not save key: {e}"));
            }
        }
        cx.notify();
    }

    pub fn discard_generated(&mut self, cx: &mut Context<Self>) {
        self.generated = None;
        self.generated_saved = false;
        self.key_error = None;
        self.mnemonic_challenge_a.zeroize();
        self.mnemonic_challenge_b.zeroize();
        cx.notify();
    }

    // ── Vault ───────────────────────────────────────────────────────────────
    pub fn refresh_vault_exists(&mut self) {
        self.vault_exists = self.vault_path.exists();
    }

    pub fn submit_vault(&mut self, cx: &mut Context<Self>) {
        if self.vault_busy || self.vault.is_some() {
            return;
        }
        let password = std::mem::take(&mut self.vault_password);
        if password.is_empty() {
            self.vault_error = Some("Enter the master password.".into());
            cx.notify();
            return;
        }
        let creating = !self.vault_path.exists();
        if creating {
            if password.chars().count() < 10 {
                self.vault_error =
                    Some("Choose a master password of at least 10 characters.".into());
                self.vault_password = password;
                cx.notify();
                return;
            }
            if self.vault_confirm != password {
                self.vault_error = Some("Master password confirmation does not match.".into());
                self.vault_password = password;
                cx.notify();
                return;
            }
        }
        self.vault_error = None;
        self.vault_busy = true;
        self.vault_confirm.zeroize();
        self.active_input = None;
        self.last_activity = Instant::now();
        cx.notify();

        let path = self.vault_path.clone();
        let remember = self.vault_remember;
        let password_for_task = zeroize::Zeroizing::new(password);
        cx.spawn(async move |this, cx| {
            let pw = password_for_task.clone();
            let p = path.clone();
            let result = cx
                .background_executor()
                .spawn(async move {
                    if p.exists() {
                        Vault::unlock(&p, pw.as_str())
                    } else {
                        Vault::create(&p, pw.as_str(), KdfParams::default())
                    }
                })
                .await;
            let keyring_result = if remember && result.is_ok() {
                Some(keyring_store::store_secret(
                    keyring_store::DEFAULT_ACCOUNT,
                    password_for_task.as_str(),
                ))
            } else {
                None
            };
            this.update(cx, |this, cx| {
                this.vault_busy = false;
                match result {
                    Ok(vault) => {
                        this.finish_vault_unlocked(vault, keyring_result);
                    }
                    Err(aegispq_vault::VaultError::InvalidPassword) => {
                        this.vault_error = Some(
                            "Incorrect master password, or the vault file has been modified. Nothing was changed."
                                .into(),
                        );
                    }
                    Err(e) => {
                        this.refresh_vault_exists();
                        this.vault_error = Some(format!("Could not open vault: {e}"));
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn finish_vault_unlocked(
        &mut self,
        vault: Vault,
        keyring_result: Option<Result<(), aegispq_vault::VaultError>>,
    ) {
        self.vault_exists = true;
        self.vault_selected = vault.entries().first().map(|e| e.id.clone());
        self.vault = Some(vault);
        self.vault_error = None;
        self.vault_password.zeroize();
        self.vault_confirm.zeroize();
        self.vault_search.zeroize();
        self.vault_category = None;
        self.active_input = None;
        self.regenerate_generator();
        self.last_activity = Instant::now();
        self.status = match keyring_result {
            Some(Ok(())) => {
                StatusMessage::success("Vault unlocked. Master password saved to OS keyring.")
            }
            Some(Err(e)) => StatusMessage::warning(format!(
                "Vault unlocked, but OS keyring could not save the password: {e}"
            )),
            None => StatusMessage::success("Vault unlocked. Auto-locks after 5 minutes idle."),
        };
    }

    pub fn unlock_from_keyring(&mut self, cx: &mut Context<Self>) {
        if self.vault_busy {
            return;
        }
        match keyring_store::load_secret(keyring_store::DEFAULT_ACCOUNT) {
            Ok(Some(password)) => {
                self.vault_password = password;
                self.submit_vault(cx);
            }
            Ok(None) => {
                self.vault_error = Some(
                    "No saved vault password was found in the OS keyring for this account.".into(),
                );
                cx.notify();
            }
            Err(e) => {
                self.vault_error = Some(format!("OS keyring is unavailable: {e}"));
                cx.notify();
            }
        }
    }

    pub fn toggle_vault_remember(&mut self, cx: &mut Context<Self>) {
        self.vault_remember = !self.vault_remember;
        cx.notify();
    }

    pub fn lock_vault(&mut self, cx: &mut Context<Self>) {
        if self.clipboard.is_armed() {
            self.clear_clipboard_if_ours(cx);
        }
        if let Some(vault) = self.vault.as_mut() {
            vault.lock();
        }
        self.vault = None;
        self.reset_vault_ui_state();
        self.active_input = None;
        self.refresh_vault_exists();
        self.status =
            StatusMessage::info("Vault locked. Decrypted secrets were wiped from memory.");
        cx.notify();
    }

    pub fn vault_categories(&self) -> Vec<(Option<EntryCategory>, &'static str, usize)> {
        let Some(vault) = self.vault.as_ref() else {
            return Vec::new();
        };
        let mut out = vec![(None, "All entries", vault.entries().len())];
        for cat in EntryCategory::ALL {
            out.push((Some(cat), cat.label(), vault.entries_in(cat).count()));
        }
        out
    }

    pub fn filtered_entries(&self) -> Vec<&VaultEntry> {
        let Some(vault) = self.vault.as_ref() else {
            return Vec::new();
        };
        let query = self.vault_search.trim().to_ascii_lowercase();
        vault
            .entries()
            .iter()
            .filter(|e| self.vault_category.is_none_or(|c| e.category == c))
            .filter(|e| {
                query.is_empty()
                    || e.title.to_ascii_lowercase().contains(&query)
                    || e.username.to_ascii_lowercase().contains(&query)
                    || e.url.to_ascii_lowercase().contains(&query)
            })
            .collect()
    }

    pub fn select_entry(&mut self, id: &str, cx: &mut Context<Self>) {
        self.vault_selected = Some(id.to_owned());
        self.entry_draft = None;
        self.confirm_delete = None;
        self.entry_show_secret = false;
        self.active_input = None;
        self.last_activity = Instant::now();
        cx.notify();
    }

    pub fn start_new_entry(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let category = self.vault_category.unwrap_or(EntryCategory::LoginPassword);
        self.entry_draft = Some(EntryDraft::new(category));
        self.confirm_delete = None;
        self.entry_show_secret = false;
        self.focus_input(InputTarget::EntryTitle, window, cx);
    }

    pub fn start_edit_entry(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(vault) = self.vault.as_ref() else {
            return;
        };
        let Some(entry) = self
            .vault_selected
            .as_deref()
            .and_then(|id| vault.entry(id))
            .cloned()
        else {
            return;
        };
        self.entry_draft = Some(EntryDraft::from_entry(&entry));
        self.confirm_delete = None;
        self.entry_show_secret = false;
        self.focus_input(InputTarget::EntryTitle, window, cx);
    }

    pub fn cancel_entry_draft(&mut self, cx: &mut Context<Self>) {
        self.entry_draft = None;
        self.entry_show_secret = false;
        self.active_input = None;
        cx.notify();
    }

    pub fn cycle_draft_category(&mut self, forward: bool, cx: &mut Context<Self>) {
        let Some(draft) = self.entry_draft.as_mut() else {
            return;
        };
        let all = EntryCategory::ALL;
        let idx = all.iter().position(|c| *c == draft.category).unwrap_or(0);
        let next = if forward {
            (idx + 1) % all.len()
        } else {
            (idx + all.len() - 1) % all.len()
        };
        draft.category = all[next];
        cx.notify();
    }

    pub fn save_entry_draft(&mut self, cx: &mut Context<Self>) {
        let Some(draft) = self.entry_draft.as_ref() else {
            return;
        };
        if draft.title.trim().is_empty() {
            self.vault_error = Some("Give the entry a title so you can find it later.".into());
            cx.notify();
            return;
        }
        if draft.secret.is_empty() {
            self.vault_error = Some("The secret value cannot be empty.".into());
            cx.notify();
            return;
        }
        let mut entry = VaultEntry::new(
            draft.category,
            draft.title.trim(),
            draft.username.trim(),
            draft.secret.clone(),
        );
        entry.totp_secret = if draft.totp_secret.trim().is_empty() {
            None
        } else {
            let normalized = aegispq_vault::normalize_base32(&draft.totp_secret);
            if totp_code(&normalized, Self::now_unix()).is_err() {
                self.vault_error = Some("TOTP secret must be valid Base32 (A–Z, 2–7).".into());
                cx.notify();
                return;
            }
            Some(normalized.to_string())
        };
        entry.url = draft.url.trim().to_owned();
        entry.notes = draft.notes.clone();

        let result: Option<Result<String, aegispq_vault::VaultError>> =
            if let Some(id) = draft.id.as_deref() {
                entry.id = id.to_owned();
                entry.created_at = draft.created_at;
                self.vault
                    .as_mut()
                    .map(|v| v.update_entry(entry.clone()).map(|_| id.to_owned()))
            } else {
                self.vault.as_mut().map(|v| v.add_entry(entry.clone()))
            };
        match result {
            Some(Ok(id)) => {
                self.vault_selected = Some(id);
                self.entry_draft = None;
                self.entry_show_secret = false;
                self.active_input = None;
                self.vault_error = None;
                self.status = StatusMessage::success("Entry encrypted and saved.");
            }
            Some(Err(e)) => {
                self.vault_error = Some(format!("Could not save entry: {e}"));
            }
            None => {
                self.vault_error = Some("Vault is locked.".into());
            }
        }
        cx.notify();
    }

    pub fn request_delete_selected(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.vault_selected.clone() else {
            return;
        };
        if self.confirm_delete.as_deref() == Some(id.as_str()) {
            let result = self.vault.as_mut().map(|v| v.remove_entry(&id));
            match result {
                Some(Ok(true)) => {
                    self.vault_selected = self
                        .vault
                        .as_ref()
                        .and_then(|v| v.entries().first())
                        .map(|e| e.id.clone());
                    self.entry_draft = None;
                    self.status = StatusMessage::success("Entry deleted and vault re-encrypted.");
                }
                Some(Ok(false)) => {
                    self.status = StatusMessage::warning("Entry was already removed.");
                }
                Some(Err(e)) => {
                    self.vault_error = Some(format!("Could not delete entry: {e}"));
                }
                None => {}
            }
            self.confirm_delete = None;
        } else {
            self.confirm_delete = Some(id);
        }
        cx.notify();
    }

    pub fn regenerate_generator(&mut self) {
        let result = match self.generator_mode {
            GeneratorMode::Password => {
                self.gen_bits = password_entropy_bits(self.gen_length, self.gen_symbols);
                generate_password(self.gen_length, self.gen_symbols)
            }
            GeneratorMode::Passphrase => {
                self.gen_bits = passphrase_entropy_bits(self.gen_words);
                generate_passphrase(self.gen_words, &self.gen_separator)
            }
        };
        match result {
            Ok(output) => self.gen_output = output,
            Err(e) => {
                self.gen_output.clear();
                self.vault_error = Some(format!("Generator error: {e}"));
            }
        }
    }

    pub fn set_generator_mode(&mut self, mode: GeneratorMode, cx: &mut Context<Self>) {
        self.generator_mode = mode;
        self.regenerate_generator();
        cx.notify();
    }

    pub fn set_gen_length(&mut self, length: usize, cx: &mut Context<Self>) {
        self.gen_length = length.clamp(8, 64);
        self.regenerate_generator();
        cx.notify();
    }

    pub fn toggle_gen_symbols(&mut self, cx: &mut Context<Self>) {
        self.gen_symbols = !self.gen_symbols;
        self.regenerate_generator();
        cx.notify();
    }

    pub fn set_gen_words(&mut self, words: usize, cx: &mut Context<Self>) {
        self.gen_words = words.clamp(3, 12);
        self.regenerate_generator();
        cx.notify();
    }

    pub fn set_gen_separator(&mut self, sep: &str, cx: &mut Context<Self>) {
        self.gen_separator = sep.to_owned();
        self.regenerate_generator();
        cx.notify();
    }

    pub fn use_generated_in_draft(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.gen_output.is_empty() {
            return;
        }
        let output = self.gen_output.clone();
        if self.entry_draft.is_none() {
            let category = match self.generator_mode {
                GeneratorMode::Password => {
                    self.vault_category.unwrap_or(EntryCategory::LoginPassword)
                }
                GeneratorMode::Passphrase => EntryCategory::SshPassphrase,
            };
            self.entry_draft = Some(EntryDraft::new(category));
        }
        if let Some(draft) = self.entry_draft.as_mut() {
            draft.secret = output;
            self.entry_show_secret = true;
        }
        self.focus_input(InputTarget::EntryTitle, window, cx);
        self.status = StatusMessage::info("Generated value placed in the entry editor.");
    }

    // ── Hosts ───────────────────────────────────────────────────────────────
    fn reload_hosts_internal(&mut self) {
        match SshConfig::load(&self.config_path) {
            Ok(cfg) => {
                self.ssh_config = cfg;
                self.host_load_error = None;
            }
            Err(e) => {
                self.host_load_error = Some(format!(
                    "Could not read {}: {e}",
                    self.config_path.display()
                ));
            }
        }
        self.host_selected.clear();
        self.host_results.clear();
        self.host_testing = None;
    }

    pub fn reload_hosts(&mut self, cx: &mut Context<Self>) {
        self.reload_hosts_internal();
        self.status = StatusMessage::info(format!(
            "Reloaded {} host{} from {}",
            self.ssh_config.concrete_hosts().count(),
            if self.ssh_config.concrete_hosts().count() == 1 {
                ""
            } else {
                "s"
            },
            self.config_path.display()
        ));
        cx.notify();
    }

    pub fn visible_hosts(&self) -> Vec<(usize, &HostEntry)> {
        let query = self.host_filter.trim().to_ascii_lowercase();
        self.ssh_config
            .hosts()
            .iter()
            .enumerate()
            .filter(|(_, h)| !h.is_wildcard)
            .filter(|(_, h)| {
                query.is_empty()
                    || h.patterns
                        .iter()
                        .any(|p| p.to_ascii_lowercase().contains(&query))
                    || h.hostname
                        .as_deref()
                        .map(|x| x.to_ascii_lowercase().contains(&query))
                        .unwrap_or(false)
                    || h.user
                        .as_deref()
                        .map(|x| x.to_ascii_lowercase().contains(&query))
                        .unwrap_or(false)
            })
            .collect()
    }

    pub fn toggle_host_selected(&mut self, idx: usize, cx: &mut Context<Self>) {
        if let Some(pos) = self.host_selected.iter().position(|i| *i == idx) {
            self.host_selected.remove(pos);
        } else {
            self.host_selected.push(idx);
        }
        self.last_activity = Instant::now();
        cx.notify();
    }

    pub fn select_all_visible_hosts(&mut self, cx: &mut Context<Self>) {
        let visible: Vec<usize> = self.visible_hosts().iter().map(|(i, _)| *i).collect();
        if visible.iter().all(|i| self.host_selected.contains(i)) {
            self.host_selected.retain(|i| !visible.contains(i));
        } else {
            for i in visible {
                if !self.host_selected.contains(&i) {
                    self.host_selected.push(i);
                }
            }
        }
        cx.notify();
    }

    pub fn test_host(&mut self, idx: usize, cx: &mut Context<Self>) {
        let Some(host) = self.ssh_config.hosts().get(idx).cloned() else {
            return;
        };
        let target_host = host.connect_host();
        let port = host.connect_port();
        self.host_testing = Some(idx);
        self.last_activity = Instant::now();
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(
                    async move { test_tcp_connection(&target_host, port, Duration::from_secs(3)) },
                )
                .await;
            this.update(cx, |this, cx| {
                this.host_testing = None;
                this.host_results.insert(idx, result);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub fn rotate_selected_hosts(&mut self, cx: &mut Context<Self>) {
        if self.host_selected.is_empty() {
            self.status = StatusMessage::warning("Select at least one host to rotate.");
            cx.notify();
            return;
        }
        let identity = self.host_identity.trim().to_owned();
        let count = self.host_selected.len();
        let indices = self.host_selected.clone();
        let update_result = self.ssh_config.set_identity_file(&indices, &identity);
        match update_result {
            Ok(changed) => match self.ssh_config.save_with_backup(&self.config_path) {
                Ok(backup) => {
                    let backup_name = backup.as_ref().map(|p| {
                        p.file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .into_owned()
                    });
                    self.host_last_backup = backup_name.clone();
                    self.reload_hosts_internal();
                    self.last_activity = Instant::now();
                    self.status = StatusMessage::success(match backup_name {
                        Some(name) => format!(
                            "Rotated IdentityFile on {changed} host{} (backup: {name})",
                            if changed == 1 { "" } else { "s" }
                        ),
                        None => format!(
                            "Wrote IdentityFile to {changed} host{} in new config",
                            if changed == 1 { "" } else { "s" }
                        ),
                    });
                }
                Err(e) => {
                    self.reload_hosts_internal();
                    self.status = StatusMessage::danger(format!(
                        "Rotation aborted — could not save config: {e}"
                    ));
                }
            },
            Err(e) => {
                self.status = StatusMessage::danger(format!("Rotation failed: {e}"));
            }
        }
        let _ = count;
        cx.notify();
    }

    // ── Migration wizard ────────────────────────────────────────────────────
    pub fn open_migrate(&mut self, record: KeyRecord, cx: &mut Context<Self>) {
        self.active_input = None;
        self.palette_open = false;
        self.migrate = Some(MigrateState {
            record,
            result: None,
            error: None,
            bound_message: None,
            bound: false,
        });
        cx.notify();
    }

    pub fn close_migrate(&mut self, cx: &mut Context<Self>) {
        self.migrate = None;
        self.rescan(cx);
    }

    pub fn run_migrate(&mut self, cx: &mut Context<Self>) {
        let Some(state) = self.migrate.as_ref() else {
            return;
        };
        if state.result.is_some() {
            return;
        }
        let record = state.record.clone();
        let target_dir = ssh_dir();
        match crate::migration::generate_replacement(&record, &target_dir, &self.ssh_config) {
            Ok(result) => {
                if let Some(state) = self.migrate.as_mut() {
                    state.result = Some(result);
                    state.error = None;
                }
                self.status =
                    StatusMessage::success("Hybrid PQC replacement key generated in ~/.ssh.");
            }
            Err(e) => {
                if let Some(state) = self.migrate.as_mut() {
                    state.error = Some(format!("Could not generate replacement key: {e}"));
                }
            }
        }
        cx.notify();
    }

    pub fn bind_migrated_hosts(&mut self, cx: &mut Context<Self>) {
        let Some(state) = self.migrate.as_ref() else {
            return;
        };
        let Some(result) = state.result.as_ref() else {
            return;
        };
        if state.bound || result.affected_hosts.is_empty() {
            return;
        }
        let indices = result.affected_hosts.clone();
        let new_private_path = result.new_private_path.clone();
        let outcome = crate::migration::bind_hosts(
            &mut self.ssh_config,
            &self.config_path,
            &indices,
            &new_private_path,
        );
        match outcome {
            Ok(backup) => {
                self.reload_hosts_internal();
                let message = match backup {
                    Some(b) => format!(
                        "Bound {} host{} to the new key. Backup: {}",
                        indices.len(),
                        if indices.len() == 1 { "" } else { "s" },
                        b.file_name().unwrap_or_default().to_string_lossy()
                    ),
                    None => format!("Bound {} host(s) to the new key.", indices.len()),
                };
                if let Some(state) = self.migrate.as_mut() {
                    state.bound = true;
                    state.bound_message = Some(message.clone());
                    state.error = None;
                }
                self.status = StatusMessage::success(message);
            }
            Err(e) => {
                self.reload_hosts_internal();
                if let Some(state) = self.migrate.as_mut() {
                    state.error = Some(format!("Could not update ~/.ssh/config: {e}"));
                }
            }
        }
        cx.notify();
    }

    /// One-click migration: generate the hybrid replacement key, write it to
    /// `~/.ssh`, and rebind every host block that referenced the old key.
    pub fn quick_migrate(&mut self, record: KeyRecord, cx: &mut Context<Self>) {
        self.open_migrate(record, cx);
        self.run_migrate(cx);
        let generated = self
            .migrate
            .as_ref()
            .map(|m| m.result.is_some())
            .unwrap_or(false);
        if generated {
            self.bind_migrated_hosts(cx);
        }
    }

    pub fn open_migrate_to_hosts(&mut self, cx: &mut Context<Self>) {
        self.migrate = None;
        self.switch_view(View::Hosts, cx);
    }

    pub fn copy_migrate_public(&mut self, cx: &mut Context<Self>) {
        let public = self
            .migrate
            .as_ref()
            .and_then(|m| m.result.as_ref())
            .map(|r| r.new_public_key.clone());
        if let Some(public) = public {
            self.copy_public(&public, "new public key", cx);
        }
    }
}

pub fn initial_appearance() -> Appearance {
    preferences::load(&preferences::preferences_path())
        .map(|p| p.appearance)
        .unwrap_or_default()
}

pub fn short_fingerprint(fingerprint: &str) -> String {
    let body = fingerprint.strip_prefix("SHA256:").unwrap_or(fingerprint);
    if body.chars().count() <= 14 {
        body.to_owned()
    } else {
        let head: String = body.chars().take(14).collect();
        format!("SHA256:{head}…")
    }
}

pub fn truncate_middle(text: &str, max_chars: usize) -> String {
    let count = text.chars().count();
    if count <= max_chars {
        return text.to_owned();
    }
    if max_chars == 0 {
        return String::new();
    }
    let head_len = max_chars.saturating_sub(1) / 2;
    let tail_len = max_chars.saturating_sub(1) - head_len;
    let head: String = text.chars().take(head_len).collect();
    let tail: String = text.chars().skip(count.saturating_sub(tail_len)).collect();
    format!("{head}…{tail}")
}

impl Drop for AegisApp {
    fn drop(&mut self) {
        self.wipe_ephemeral_secrets();
    }
}

impl gpui::Focusable for AegisApp {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl gpui::Render for AegisApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::views::render_app(self, window, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_filter_matches_tokens() {
        let items: Vec<_> = PALETTE_ITEMS
            .iter()
            .filter(|i| {
                format!("{} {}", i.label, i.hint)
                    .to_ascii_lowercase()
                    .contains("vault")
            })
            .collect();
        assert!(items.iter().any(|i| i.action == PaletteAction::GoVault));
        assert!(items.iter().any(|i| i.action == PaletteAction::LockVault));

        assert!(
            PALETTE_ITEMS
                .iter()
                .any(|item| item.action == PaletteAction::GoSettings)
        );
    }

    #[test]
    fn application_menu_actions_are_in_the_command_palette() {
        for action in [
            PaletteAction::OpenPalette,
            PaletteAction::CheckUpdates,
            PaletteAction::ZoomIn,
            PaletteAction::ZoomOut,
            PaletteAction::ResetZoom,
            PaletteAction::CloseWindow,
            PaletteAction::Quit,
        ] {
            assert!(PALETTE_ITEMS.iter().any(|item| item.action == action));
        }
    }

    #[test]
    fn fingerprint_helpers_truncate_without_overflow() {
        assert_eq!(
            short_fingerprint("SHA256:abcdefghijklmnop"),
            "SHA256:abcdefghijklmn…"
        );
        assert_eq!(short_fingerprint("SHA256:short"), "short");
        let long = "ssh-mldsa44-ed25519 ".to_owned() + &"A".repeat(1500) + " comment";
        let t = truncate_middle(&long, 60);
        assert_eq!(t.chars().count(), 60);
        assert!(t.contains('…'));
    }

    #[test]
    fn default_vault_path_ends_with_vault_file() {
        let p = default_vault_path();
        assert_eq!(p.file_name().unwrap(), "vault.aegis");
    }

    #[test]
    fn validate_file_path_rejects_invalid_and_accepts_valid() {
        let tmp = tempfile::tempdir().unwrap();
        let dir_str = tmp.path().display().to_string();

        assert!(validate_file_path("", "Vault", false).is_err());
        assert!(validate_file_path("   ", "Vault", false).is_err());
        assert!(validate_file_path(&dir_str, "Vault", false).is_err());

        let nested = tmp.path().join("missing").join("vault.aegis");
        assert!(validate_file_path(&nested.display().to_string(), "Vault", false).is_err());

        let created = validate_file_path(&nested.display().to_string(), "Vault", true).unwrap();
        assert_eq!(created, nested);
        assert!(nested.parent().unwrap().is_dir());

        let file_as_parent = nested.clone();
        std::fs::write(&file_as_parent, b"x").unwrap();
        let under_file = file_as_parent.join("child.aegis");
        assert!(validate_file_path(&under_file.display().to_string(), "Vault", true).is_err());
    }

    #[test]
    fn preferences_round_trip_and_omit_none_paths() {
        let legacy: Preferences =
            serde_json::from_str(r#"{"zoom_percent":120,"appearance":"dark"}"#).unwrap();
        assert_eq!(legacy.zoom_percent, 120);
        assert!(legacy.config_path.is_none());
        assert!(legacy.vault_path.is_none());
        let json = serde_json::to_string(&legacy).unwrap();
        assert!(!json.contains("config_path"));
        assert!(!json.contains("vault_path"));

        let custom = Preferences {
            zoom_percent: 100,
            appearance: Appearance::default(),
            config_path: Some(PathBuf::from("/tmp/ssh_config")),
            vault_path: Some(PathBuf::from("/tmp/custom.aegis")),
        };
        let encoded = serde_json::to_string(&custom).unwrap();
        let decoded: Preferences = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded, custom);
    }
}
