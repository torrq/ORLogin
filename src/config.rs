use crate::storage;
use serde::{Deserialize, Serialize};
use std::path::Path;

// Win32 modifier / virtual-key constants matching C++ settings.h
pub const MOD_ALT: u32 = 0x0001;
pub const MOD_CONTROL: u32 = 0x0002;
pub const MOD_SHIFT: u32 = 0x0004;
pub const MOD_WIN: u32 = 0x0008;
pub const MOD_MASK: u32 = MOD_ALT | MOD_CONTROL | MOD_SHIFT | MOD_WIN;

/// Current plain-JSON settings schema version.
/// v7 = GPUI port, next/previous account hotkeys, per-account hotkeys and server types.
pub const SETTINGS_VERSION: u32 = 7;
pub const DEFAULT_WINDOW_WIDTH: f32 = 960.0;
pub const DEFAULT_WINDOW_HEIGHT: f32 = 720.0;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedWindowBounds {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub maximized: bool,
}

impl Default for SavedWindowBounds {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            width: DEFAULT_WINDOW_WIDTH,
            height: DEFAULT_WINDOW_HEIGHT,
            maximized: false,
        }
    }
}

impl SavedWindowBounds {
    pub fn is_valid(&self) -> bool {
        self.x.is_finite()
            && self.y.is_finite()
            && self.width.is_finite()
            && self.height.is_finite()
            && self.width >= 500.0
            && self.height >= 360.0
            && self.width <= 16384.0
            && self.height <= 16384.0
    }
}

/// A global hotkey binding: Win32 modifier mask + virtual-key. `vk == 0` means "no key".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Hotkey {
    pub mods: u32,
    pub vk: u32,
}

impl Hotkey {
    pub const NONE: Hotkey = Hotkey { mods: 0, vk: 0 };

    /// Masks unknown modifier bits and rejects out-of-range virtual keys (-> `NONE`).
    pub fn new(mods: u32, vk: u32) -> Self {
        if vk == 0 || vk > 0xFE {
            Self::NONE
        } else {
            Self {
                mods: mods & MOD_MASK,
                vk,
            }
        }
    }

    pub fn is_set(self) -> bool {
        self.vk != 0
    }
}

/// Game server an account belongs to.
///
/// Stored in the vault as a short stable string id so more server types can be added later.
/// Ids this build does not recognise are preserved verbatim (`Other`) and round-trip through
/// save/load untouched instead of being silently coerced to Highrate.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum ServerType {
    #[default]
    Highrate,
    Midrate,
    Other(String),
}

impl ServerType {
    /// Server types selectable in the UI. Extend this list when adding a new server.
    pub const KNOWN: [ServerType; 2] = [ServerType::Highrate, ServerType::Midrate];

    pub fn id(&self) -> &str {
        match self {
            ServerType::Highrate => "HR",
            ServerType::Midrate => "MR",
            ServerType::Other(s) => s.as_str(),
        }
    }

    pub fn from_id(id: &str) -> Self {
        match id.trim().to_ascii_uppercase().as_str() {
            "HR" => ServerType::Highrate,
            "MR" => ServerType::Midrate,
            _ => ServerType::Other(id.to_owned()),
        }
    }

    pub fn label(&self) -> String {
        match self {
            ServerType::Highrate => "Highrate".to_owned(),
            ServerType::Midrate => "Midrate".to_owned(),
            ServerType::Other(s) => format!("Unknown ({s})"),
        }
    }

    /// Process / memory profile for this server, if this build supports it.
    pub fn profile(&self) -> Option<crate::game::addresses::ServerProfile> {
        match self {
            ServerType::Highrate => Some(crate::game::addresses::HIGH_RATE),
            ServerType::Midrate => Some(crate::game::addresses::MID_RATE),
            ServerType::Other(_) => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum LoginSequence {
    IdTabPassword = 0,
    PasswordOnly = 1,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum InputMethod {
    PostMessage = 0,
    SendInput = 1,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortColumn {
    Label,
    Username,
}

/// Security-critical settings stored encrypted and authenticated inside the Vault payload (v2+).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VaultSettings {
    pub sequence: LoginSequence,
    pub clear_id_field: bool,
    pub press_enter: bool,
    pub input_method: InputMethod,
    pub key_delay_ms: i32,
    pub enter_delay_ms: i32,
    pub tab_delay_ms: i32,
    pub clear_delay_ms: i32,
    pub key_hold_ms: i32,
    pub auto_lock_minutes: i32,
    pub require_login_screen: bool,
}

impl Default for VaultSettings {
    fn default() -> Self {
        Self {
            sequence: LoginSequence::IdTabPassword,
            clear_id_field: true,
            press_enter: true,
            input_method: InputMethod::PostMessage,
            key_delay_ms: 15,
            enter_delay_ms: 475,
            tab_delay_ms: 25,
            clear_delay_ms: 3,
            key_hold_ms: 10,
            auto_lock_minutes: 15,
            require_login_screen: true,
        }
    }
}

impl VaultSettings {
    pub fn clamp(&mut self) {
        self.key_delay_ms = self.key_delay_ms.clamp(1, 200);
        self.enter_delay_ms = self.enter_delay_ms.clamp(20, 1000);
        self.tab_delay_ms = self.tab_delay_ms.clamp(5, 500);
        self.clear_delay_ms = self.clear_delay_ms.clamp(1, 50);
        self.key_hold_ms = self.key_hold_ms.clamp(2, 100);
        self.auto_lock_minutes = self.auto_lock_minutes.clamp(0, 240);
    }
}

/// Application-wide settings combining cosmetic UI JSON preferences and vault-backed settings.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    // Cosmetic / startup preferences (stored in plaintext ORLogin.settings.json)
    pub dark_theme: bool,
    pub hotkey_vk: u32,
    pub hotkey_mods: u32,
    /// Select the next account (displayed order, wraps). Default: none.
    pub next_account_hotkey: Hotkey,
    /// Select the previous account (displayed order, wraps). Default: none.
    pub prev_account_hotkey: Hotkey,
    pub hide_from_capture: bool,
    /// Seconds of inactivity (or window unfocus) before accounts auto-hide (`0` = disabled).
    pub auto_hide_seconds: i32,
    pub sort_column: SortColumn,
    pub sort_ascending: bool,
    /// Primary grouping order: `true` = HR before MR (default), `false` = MR before HR.
    pub server_hr_first: bool,
    /// Last saved window size, position, and maximized state (`None` = default centered).
    pub window_bounds: Option<SavedWindowBounds>,

    // Security-critical preferences (synchronized with encrypted vault payload)
    pub sequence: LoginSequence,
    pub clear_id_field: bool,
    pub press_enter: bool,
    pub input_method: InputMethod,
    pub key_delay_ms: i32,
    pub enter_delay_ms: i32,
    pub tab_delay_ms: i32,
    pub clear_delay_ms: i32,
    pub key_hold_ms: i32,
    pub auto_lock_minutes: i32,
    pub require_login_screen: bool,
}

impl Default for Settings {
    fn default() -> Self {
        let vs = VaultSettings::default();
        Self {
            dark_theme: true,
            hotkey_vk: 'L' as u32,
            hotkey_mods: MOD_CONTROL | MOD_SHIFT,
            next_account_hotkey: Hotkey::NONE,
            prev_account_hotkey: Hotkey::NONE,
            hide_from_capture: false,
            auto_hide_seconds: 0,
            sort_column: SortColumn::Label,
            sort_ascending: true,
            server_hr_first: true,
            window_bounds: None,
            sequence: vs.sequence,
            clear_id_field: vs.clear_id_field,
            press_enter: vs.press_enter,
            input_method: vs.input_method,
            key_delay_ms: vs.key_delay_ms,
            enter_delay_ms: vs.enter_delay_ms,
            tab_delay_ms: vs.tab_delay_ms,
            clear_delay_ms: vs.clear_delay_ms,
            key_hold_ms: vs.key_hold_ms,
            auto_lock_minutes: vs.auto_lock_minutes,
            require_login_screen: vs.require_login_screen,
        }
    }
}

impl Settings {
    pub fn to_vault_settings(&self) -> VaultSettings {
        VaultSettings {
            sequence: self.sequence,
            clear_id_field: self.clear_id_field,
            press_enter: self.press_enter,
            input_method: self.input_method,
            key_delay_ms: self.key_delay_ms,
            enter_delay_ms: self.enter_delay_ms,
            tab_delay_ms: self.tab_delay_ms,
            clear_delay_ms: self.clear_delay_ms,
            key_hold_ms: self.key_hold_ms,
            auto_lock_minutes: self.auto_lock_minutes,
            require_login_screen: self.require_login_screen,
        }
    }

    pub fn from_vault_settings(&mut self, vs: &VaultSettings) {
        self.sequence = vs.sequence;
        self.clear_id_field = vs.clear_id_field;
        self.press_enter = vs.press_enter;
        self.input_method = vs.input_method;
        self.key_delay_ms = vs.key_delay_ms;
        self.enter_delay_ms = vs.enter_delay_ms;
        self.tab_delay_ms = vs.tab_delay_ms;
        self.clear_delay_ms = vs.clear_delay_ms;
        self.key_hold_ms = vs.key_hold_ms;
        self.auto_lock_minutes = vs.auto_lock_minutes;
        self.require_login_screen = vs.require_login_screen;
    }
}

#[derive(Serialize, Deserialize)]
struct PlainSettingsJson {
    /// Absent in files written by v6 and earlier (treated as 0 -> migrated to v7 on load).
    #[serde(rename = "settingsVersion", default)]
    settings_version: u32,
    #[serde(default = "default_theme_str")]
    theme: String,
    #[serde(rename = "hotkeyVk", default = "default_hotkey_vk")]
    hotkey_vk: u32,
    #[serde(rename = "hotkeyMods", default = "default_hotkey_mods")]
    hotkey_mods: u32,
    #[serde(rename = "nextAccountHotkeyVk", default)]
    next_vk: u32,
    #[serde(rename = "nextAccountHotkeyMods", default)]
    next_mods: u32,
    #[serde(rename = "prevAccountHotkeyVk", default)]
    prev_vk: u32,
    #[serde(rename = "prevAccountHotkeyMods", default)]
    prev_mods: u32,
    #[serde(rename = "hideFromCapture", default)]
    hide_from_capture: bool,
    #[serde(rename = "autoHideSeconds", default)]
    auto_hide_seconds: i32,
    #[serde(rename = "sortColumn", default = "default_sort_column_str")]
    sort_column: String,
    #[serde(rename = "sortAscending", default = "default_sort_ascending")]
    sort_ascending: bool,
    #[serde(rename = "serverHrFirst", default = "default_server_hr_first")]
    server_hr_first: bool,
    #[serde(rename = "windowBounds", default, skip_serializing_if = "Option::is_none")]
    window_bounds: Option<SavedWindowBounds>,
}

fn default_theme_str() -> String {
    "dark".to_owned()
}

fn default_hotkey_vk() -> u32 {
    'L' as u32
}

fn default_hotkey_mods() -> u32 {
    MOD_CONTROL | MOD_SHIFT
}

fn default_sort_column_str() -> String {
    "label".to_owned()
}

fn default_sort_ascending() -> bool {
    true
}

fn default_server_hr_first() -> bool {
    true
}

pub fn load_settings(path: &Path) -> Settings {
    let mut s = Settings::default();
    let Ok(text) = storage::read_text_file(path) else {
        return s;
    };
    let Ok(parsed) = serde_json::from_str::<PlainSettingsJson>(&text) else {
        return s;
    };

    // Migration notes: v6 (and earlier) files have no `settingsVersion` and none of the account
    // hotkey keys; serde defaults supply "no key" for those, so every older file loads cleanly.
    // A file claiming a *newer* version than this build is read best-effort (unknown keys ignored).
    let _from_version = parsed.settings_version;

    s.dark_theme = parsed.theme != "light";
    s.hotkey_mods = parsed.hotkey_mods & MOD_MASK;
    s.hotkey_vk = if parsed.hotkey_vk > 0xFE {
        'L' as u32
    } else {
        parsed.hotkey_vk
    };
    s.next_account_hotkey = Hotkey::new(parsed.next_mods, parsed.next_vk);
    s.prev_account_hotkey = Hotkey::new(parsed.prev_mods, parsed.prev_vk);
    s.hide_from_capture = parsed.hide_from_capture;
    s.auto_hide_seconds = if parsed.auto_hide_seconds > 0 {
        parsed.auto_hide_seconds.clamp(5, 300)
    } else {
        0
    };
    s.sort_column = if parsed.sort_column.eq_ignore_ascii_case("username") {
        SortColumn::Username
    } else {
        SortColumn::Label
    };
    s.sort_ascending = parsed.sort_ascending;
    s.server_hr_first = parsed.server_hr_first;
    s.window_bounds = parsed.window_bounds.filter(|b| b.is_valid());
    s
}

/// True if the settings file exists but predates the current schema (so it should be rewritten).
pub fn settings_file_needs_migration(path: &Path) -> bool {
    let Ok(text) = storage::read_text_file(path) else {
        return false;
    };
    serde_json::from_str::<PlainSettingsJson>(&text)
        .map(|p| p.settings_version < SETTINGS_VERSION)
        .unwrap_or(false)
}

pub fn save_settings(path: &Path, s: &Settings) -> std::io::Result<()> {
    let json_obj = PlainSettingsJson {
        settings_version: SETTINGS_VERSION,
        theme: if s.dark_theme { "dark" } else { "light" }.to_owned(),
        hotkey_vk: s.hotkey_vk,
        hotkey_mods: s.hotkey_mods & MOD_MASK,
        next_vk: s.next_account_hotkey.vk,
        next_mods: s.next_account_hotkey.mods,
        prev_vk: s.prev_account_hotkey.vk,
        prev_mods: s.prev_account_hotkey.mods,
        hide_from_capture: s.hide_from_capture,
        auto_hide_seconds: s.auto_hide_seconds,
        sort_column: match s.sort_column {
            SortColumn::Label => "label",
            SortColumn::Username => "username",
        }
        .to_owned(),
        sort_ascending: s.sort_ascending,
        server_hr_first: s.server_hr_first,
        window_bounds: s.window_bounds.filter(|b| b.is_valid()),
    };
    let serialized = serde_json::to_string_pretty(&json_obj)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    storage::write_text_file_atomic(path, &serialized)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn settings_json_roundtrip_and_sanitization() {
        let dir = std::env::temp_dir().join("orlogin_test_settings");
        let _ = fs::create_dir_all(&dir);
        let path = dir.join("ORLogin.settings.json");

        let s = Settings {
            dark_theme: false,
            hotkey_vk: 0x74, // F5
            hotkey_mods: MOD_ALT | MOD_SHIFT,
            next_account_hotkey: Hotkey::new(MOD_CONTROL, 0x27), // Ctrl+Right
            prev_account_hotkey: Hotkey::new(MOD_CONTROL, 0x25), // Ctrl+Left
            hide_from_capture: false,
            sort_column: SortColumn::Username,
            sort_ascending: false,
            // Tamper-sensitive fields should NOT be persisted in plain JSON.
            auto_lock_minutes: 0,
            ..Default::default()
        };
        save_settings(&path, &s).unwrap();

        let raw = fs::read_to_string(&path).unwrap();
        assert!(!raw.contains("autoLockMinutes"));
        assert!(!raw.contains("keyDelayMs"));
        assert!(raw.contains("\"settingsVersion\": 7"));

        let loaded = load_settings(&path);
        assert!(!loaded.dark_theme);
        assert_eq!(loaded.hotkey_vk, 0x74);
        assert_eq!(loaded.hotkey_mods, MOD_ALT | MOD_SHIFT);
        assert_eq!(loaded.next_account_hotkey, Hotkey::new(MOD_CONTROL, 0x27));
        assert_eq!(loaded.prev_account_hotkey, Hotkey::new(MOD_CONTROL, 0x25));
        assert!(!loaded.hide_from_capture);
        assert_eq!(loaded.sort_column, SortColumn::Username);
        assert!(!loaded.sort_ascending);
        assert_eq!(loaded.auto_lock_minutes, 15);
        assert!(!settings_file_needs_migration(&path));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn v6_settings_file_migrates_with_no_account_hotkeys() {
        let dir = std::env::temp_dir().join("orlogin_test_settings_v6");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("ORLogin.settings.json");
        fs::write(
            &path,
            r#"{ "theme": "light", "hotkeyVk": 116, "hotkeyMods": 2, "hideFromCapture": true,
                 "sortColumn": "username", "sortAscending": false }"#,
        )
        .unwrap();

        assert!(settings_file_needs_migration(&path));
        let s = load_settings(&path);
        assert!(!s.dark_theme);
        assert_eq!((s.hotkey_mods, s.hotkey_vk), (MOD_CONTROL, 0x74));
        assert!(s.hide_from_capture);
        assert_eq!(s.sort_column, SortColumn::Username);
        assert!(!s.next_account_hotkey.is_set());
        assert!(!s.prev_account_hotkey.is_set());

        save_settings(&path, &s).unwrap();
        assert!(!settings_file_needs_migration(&path));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn hotkey_sanitizes_and_server_type_ids_roundtrip() {
        assert_eq!(Hotkey::new(0xFF, 0), Hotkey::NONE);
        assert_eq!(Hotkey::new(0xFF, 0x100), Hotkey::NONE);
        assert_eq!(Hotkey::new(0xFF, 0x70).mods, MOD_MASK);

        assert_eq!(ServerType::from_id("HR"), ServerType::Highrate);
        assert_eq!(ServerType::from_id("mr"), ServerType::Midrate);
        let other = ServerType::from_id("XYZ");
        assert_eq!(other, ServerType::Other("XYZ".to_owned()));
        assert_eq!(other.id(), "XYZ");
        assert!(other.profile().is_none());
    }
}
