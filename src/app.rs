use crate::config::{
    self, Hotkey, InputMethod, LoginSequence, SavedWindowBounds, ServerType, Settings, SortColumn,
    VaultSettings, DEFAULT_WINDOW_HEIGHT, DEFAULT_WINDOW_WIDTH,
};
use crate::game::monitor::{ClientInfo, ClientMonitor, ClientState, LoginFieldFocus};
use crate::input::typer::{Typer, TyperJob};
use crate::security::secure::{wipe_string, ProtectedSecret, SecureBytes};
use crate::security::vault::{Account, Vault};
use crate::storage;
use crate::theme::{
    self, header_gradient, with_alpha, ThemePalette, DEFAULT_UI_FONT_SIZE,
};
use crate::win_bridge::{
    self, HotkeyBinding, HotkeyCapture, WinBridge, WinEvent, HK_ACCOUNT_BASE, HK_LOGIN,
    HK_NEXT_ACCOUNT, HK_PREV_ACCOUNT,
};
use crossbeam_channel::Receiver;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::link::Link;
use gpui_kit::component::slider::{Slider, SliderEvent, SliderState, SliderValue};
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::{Disableable as _, Sizable as _, Size, TitleBar};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    div, img, px, rgb, size, AnyElement, App, AppContext as _, Context, ElementId, Entity,
    FocusHandle, FontWeight, Hsla, Image, ImageFormat, InteractiveElement as _, IntoElement,
    KeyDownEvent, ObjectFit, ParentElement as _, StatefulInteractiveElement as _, Styled as _,
    StyledImage as _, Subscription, Window, WindowBounds,
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use zeroize::Zeroize;

pub const VERSION_LABEL: &str = "v7";
const GITHUB_URL: &str = "https://github.com/torrq/ORLogin";
const ICON_SVG: &[u8] = include_bytes!("../assets/icon.svg");
const SEND_SVG: &[u8] = include_bytes!("../assets/send.svg");
const SEND_DARK_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24"><path fill="#111827" d="M3.4 20.4 20.85 12.92a1 1 0 0 0 0-1.84L3.4 3.6a1 1 0 0 0-1.39 1.07l1.2 5.43a1 1 0 0 0 .82.77l8.22 1.13-8.22 1.13a1 1 0 0 0-.82.77l-1.2 5.43a1 1 0 0 0 1.39 1.07Z"/></svg>"##;
const ADD_USER_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="#ffffff" d="M15 12c2.21 0 4-1.79 4-4s-1.79-4-4-4-4 1.79-4 4 1.79 4 4 4Zm-9-2V7H4v3H1v2h3v3h2v-3h3v-2H6Zm9 4c-2.67 0-8 1.34-8 4v2h16v-2c0-2.66-5.33-4-8-4Z"/></svg>"##;
const GEAR_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#9CA3B0" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.85 1 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg>"##;
const EDIT_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#58A6FF" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 20h9"/><path d="M16.5 3.5a2.121 2.121 0 0 1 3 3L7 19l-4 1 1-4L16.5 3.5z"/></svg>"##;
const DELETE_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#F87171" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="3 6 5 6 21 6"/><path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"/></svg>"##;
const LOCK_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#F59E0B" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="11" width="18" height="11" rx="2" ry="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/></svg>"##;
const CHECK_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="#ffffff" d="M9 16.17 4.83 12l-1.42 1.41L9 19 21 7l-1.41-1.41z"/></svg>"##;
const RESET_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#9CA3B0" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="1 4 1 10 7 10"/><path d="M3.51 15a9 9 0 1 0 2.13-9.36L1 10"/></svg>"##;
const CLOSE_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#9CA3B0" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/></svg>"##;
const KEYBOARD_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#58A6FF" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="4" width="20" height="16" rx="2" ry="2"/><path d="M6 8h.01M10 8h.01M14 8h.01M18 8h.01M8 12h.01M12 12h.01M16 12h.01M7 16h10"/></svg>"##;
const CLOCK_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#58A6FF" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><polyline points="12 6 12 12 16 14"/></svg>"##;
const KEY_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#F59E0B" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 2l-2 2m-7.61 7.61a5.5 5.5 0 1 1-7.778 7.778 5.5 5.5 0 0 1 7.777-7.777zm0 0L15.5 7.5m0 0l3 3L22 7l-3-3m-3.5 3.5L19 4"/></svg>"##;
const INFO_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#58A6FF" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="12" y1="16" x2="12" y2="12"/><line x1="12" y1="8" x2="12.01" y2="8"/></svg>"##;
const SUN_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#FBBF24" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41"/></svg>"##;
const MOON_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#3B82F6" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"/></svg>"##;
const EYE_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#9CA3B0" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z"/><circle cx="12" cy="12" r="3"/></svg>"##;
const EYE_OFF_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#58A6FF" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M17.94 17.94A10.07 10.07 0 0 1 12 20c-7 0-11-8-11-8a18.45 18.45 0 0 1 5.06-5.94M9.9 4.24A9.12 9.12 0 0 1 12 4c7 0 11 8 11 8a18.5 18.5 0 0 1-2.16 3.19m-6.72-1.07a3 3 0 1 1-4.24-4.24"/><line x1="1" y1="1" x2="23" y2="23"/></svg>"##;
const TICK_MS: u64 = 30;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Modal {
    None,
    Account,
    Settings,
    Hotkeys,
    About,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum SettingsTab {
    Input,
    Timing,
    Password,
    Info,
}

/// What the next captured key combination is assigned to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum CaptureTarget {
    Login,
    NextAccount,
    PrevAccount,
    /// Index into the vault account list.
    Account(usize),
}

struct StatusMessage {
    text: String,
    color: Hsla,
    expiry: Instant,
}

pub struct ORLoginApp {
    hwnd_raw: isize,
    settings_path: PathBuf,
    settings: Settings,
    vault: Vault,
    monitor: ClientMonitor,
    typer: Typer,
    bridge: WinBridge,
    win_rx: Receiver<WinEvent>,
    /// Registration result per hotkey id (false = key combo already taken by another app).
    hk_status: HashMap<i32, bool>,
    capture: Option<CaptureTarget>,

    // Text inputs. NOTE: GPUI text state cannot be zeroized like the old egui `String` buffers;
    // secrets are cleared (`set_value("")`) as soon as they are consumed / on lock.
    master_input: Entity<InputState>,
    master_confirm_input: Entity<InputState>,
    cm_cur_input: Entity<InputState>,
    cm_new_input: Entity<InputState>,
    cm_confirm_input: Entity<InputState>,
    acct_label_input: Entity<InputState>,
    acct_user_input: Entity<InputState>,
    acct_pw_input: Entity<InputState>,

    sl_autolock: Entity<SliderState>,
    sl_autohide: Entity<SliderState>,
    sl_key: Entity<SliderState>,
    sl_enter: Entity<SliderState>,
    sl_tab: Entity<SliderState>,
    sl_clear: Entity<SliderState>,
    sl_hold: Entity<SliderState>,

    logo: Arc<Image>,
    logo_sm: Arc<Image>,
    icon_lock: Arc<Image>,
    icon_sun: Arc<Image>,
    icon_moon: Arc<Image>,
    icon_eye: Arc<Image>,
    icon_eye_off: Arc<Image>,
    icon_add: Arc<Image>,
    icon_gear: Arc<Image>,
    icon_send: Arc<Image>,
    icon_send_dark: Arc<Image>,
    icon_edit: Arc<Image>,
    icon_delete: Arc<Image>,
    icon_check: Arc<Image>,
    icon_reset: Arc<Image>,
    icon_close: Arc<Image>,
    icon_keyboard: Arc<Image>,
    icon_clock: Arc<Image>,
    icon_key: Arc<Image>,
    icon_info: Arc<Image>,

    modal: Modal,
    settings_tab: SettingsTab,
    editing_index: Option<usize>,
    acct_server: ServerType,
    show_acc_pw: bool,
    hide_accounts: bool,
    confirm_delete_index: Option<usize>,

    failed_unlocks: u32,
    cooldown_until: Option<Instant>,
    last_client_refresh: Instant,
    last_activity: Instant,
    layout_dirty_at: Option<Instant>,
    status: Option<StatusMessage>,
    focus_handle: FocusHandle,
    _subs: Vec<Subscription>,
}

impl Drop for ORLoginApp {
    fn drop(&mut self) {
        self.vault.lock();
    }
}

fn new_input(window: &mut Window, cx: &mut Context<ORLoginApp>, placeholder: &str, masked: bool) -> Entity<InputState> {
    let ph = placeholder.to_owned();
    cx.new(|cx| InputState::new(window, cx).placeholder(ph).masked(masked))
}

fn new_slider(cx: &mut Context<ORLoginApp>, min: f32, max: f32, val: f32) -> Entity<SliderState> {
    cx.new(|_| SliderState::new().min(min).max(max).step(1.0).default_value(val))
}

impl ORLoginApp {
    pub fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        storage_dir: PathBuf,
        settings: Settings,
    ) -> Self {
        theme::apply_gpui_theme(settings.dark_theme, DEFAULT_UI_FONT_SIZE, cx);
        theme::apply_ui_font_size(DEFAULT_UI_FONT_SIZE, Some(window), cx);

        let hwnd_raw = window
            .window_handle()
            .ok()
            .and_then(|wh| match wh.as_raw() {
                RawWindowHandle::Win32(h) => Some(h.hwnd.get()),
                _ => None,
            })
            .unwrap_or(0);

        let (bridge, win_rx) = WinBridge::spawn(Vec::new());

        let mut monitor = ClientMonitor::for_all_known_servers();
        monitor.refresh();

        let master_input = new_input(window, cx, "Master password", true);
        let master_confirm_input = new_input(window, cx, "Confirm master password", true);
        let cm_cur_input = new_input(window, cx, "Current master password", true);
        let cm_new_input = new_input(window, cx, "New master password", true);
        let cm_confirm_input = new_input(window, cx, "Confirm new master password", true);
        let acct_label_input = new_input(window, cx, "e.g. Main / Priest / Vendor", false);
        let acct_user_input = new_input(window, cx, "Game account username", false);
        let acct_pw_input = new_input(window, cx, "Game account password", true);

        let sl_autolock = new_slider(cx, 1.0, 60.0, settings.auto_lock_minutes.max(1) as f32);
        let sl_autohide = cx.new(|_| {
            SliderState::new()
                .min(5.0)
                .max(300.0)
                .step(5.0)
                .default_value(if settings.auto_hide_seconds > 0 {
                    settings.auto_hide_seconds as f32
                } else {
                    30.0
                })
        });
        let sl_key = new_slider(cx, 1.0, 60.0, settings.key_delay_ms as f32);
        let sl_enter = new_slider(cx, 50.0, 1000.0, settings.enter_delay_ms as f32);
        let sl_tab = new_slider(cx, 5.0, 200.0, settings.tab_delay_ms as f32);
        let sl_clear = new_slider(cx, 1.0, 30.0, settings.clear_delay_ms as f32);
        let sl_hold = new_slider(cx, 2.0, 50.0, settings.key_hold_ms as f32);

        let mut subs: Vec<Subscription> = Vec::new();

        // Enter submits the unlock / create forms.
        subs.push(cx.subscribe_in(
            &master_input,
            window,
            |this, _, ev: &InputEvent, window, cx| {
                if matches!(ev, InputEvent::PressEnter { .. }) {
                    if this.vault.exists() {
                        this.try_unlock(window, cx);
                    } else {
                        let c = this.master_confirm_input.clone();
                        c.update(cx, |s, cx| s.focus(window, cx));
                    }
                }
            },
        ));
        subs.push(cx.subscribe_in(
            &master_confirm_input,
            window,
            |this, _, ev: &InputEvent, window, cx| {
                if matches!(ev, InputEvent::PressEnter { .. }) && !this.vault.exists() {
                    this.try_create_vault(window, cx);
                }
            },
        ));
        subs.push(cx.subscribe_in(
            &cm_confirm_input,
            window,
            |this, _, ev: &InputEvent, window, cx| {
                if matches!(ev, InputEvent::PressEnter { .. }) {
                    this.try_change_master(window, cx);
                }
            },
        ));
        for inp in [&acct_label_input, &acct_user_input, &acct_pw_input] {
            subs.push(cx.subscribe_in(
                inp,
                window,
                |this, _, ev: &InputEvent, window, cx| {
                    if matches!(ev, InputEvent::PressEnter { .. }) {
                        this.submit_account_form(window, cx);
                    }
                },
            ));
        }

        // Timing / auto-lock / auto-hide sliders -> settings (persisted immediately).
        subs.push(cx.subscribe(&sl_autolock, |this, _, ev: &SliderEvent, cx| {
            if let SliderEvent::Change(SliderValue::Single(v)) = ev {
                if this.settings.auto_lock_minutes > 0 {
                    this.settings.auto_lock_minutes = (*v as i32).clamp(1, 60);
                    this.save_settings();
                    cx.notify();
                }
            }
        }));
        subs.push(cx.subscribe(&sl_autohide, |this, _, ev: &SliderEvent, cx| {
            if let SliderEvent::Change(SliderValue::Single(v)) = ev {
                if this.settings.auto_hide_seconds > 0 {
                    this.settings.auto_hide_seconds = (*v as i32).clamp(5, 300);
                    this.save_settings();
                    cx.notify();
                }
            }
        }));
        macro_rules! timing_sub {
            ($slider:expr, $field:ident) => {
                subs.push(cx.subscribe(&$slider, |this, _, ev: &SliderEvent, cx| {
                    if let SliderEvent::Change(SliderValue::Single(v)) = ev {
                        this.settings.$field = *v as i32;
                        this.save_settings();
                        cx.notify();
                    }
                }));
            };
        }
        timing_sub!(sl_key, key_delay_ms);
        timing_sub!(sl_enter, enter_delay_ms);
        timing_sub!(sl_tab, tab_delay_ms);
        timing_sub!(sl_clear, clear_delay_ms);
        timing_sub!(sl_hold, key_hold_ms);

        subs.push(cx.observe_window_bounds(window, |this, window, _cx| {
            let saved = capture_window_bounds(window);
            if saved.is_valid() && this.settings.window_bounds != Some(saved) {
                this.settings.window_bounds = Some(saved);
                this.layout_dirty_at = Some(Instant::now());
            }
        }));
        subs.push(cx.on_app_quit(|this, _cx| {
            this.flush_layout_if_dirty(true);
            async {}
        }));

        let app = Self {
            hwnd_raw,
            settings_path: storage_dir.join("ORLogin.settings.json"),
            settings,
            vault: Vault::new(storage_dir.join("ORLogin.vault")),
            monitor,
            typer: Typer::new(),
            bridge,
            win_rx,
            hk_status: HashMap::new(),
            capture: None,
            master_input,
            master_confirm_input,
            cm_cur_input,
            cm_new_input,
            cm_confirm_input,
            acct_label_input,
            acct_user_input,
            acct_pw_input,
            sl_autolock,
            sl_autohide,
            sl_key,
            sl_enter,
            sl_tab,
            sl_clear,
            sl_hold,
            logo: Arc::new(Image::from_bytes(
                ImageFormat::Svg,
                String::from_utf8_lossy(ICON_SVG)
                    .replacen("width=\"512\" height=\"512\"", "width=\"96\" height=\"96\"", 1)
                    .into_bytes(),
            )),
            logo_sm: Arc::new(Image::from_bytes(
                ImageFormat::Svg,
                String::from_utf8_lossy(ICON_SVG)
                    .replacen("width=\"512\" height=\"512\"", "width=\"32\" height=\"32\"", 1)
                    .into_bytes(),
            )),
            icon_lock: Arc::new(Image::from_bytes(ImageFormat::Svg, LOCK_SVG.to_vec())),
            icon_sun: Arc::new(Image::from_bytes(ImageFormat::Svg, SUN_SVG.to_vec())),
            icon_moon: Arc::new(Image::from_bytes(ImageFormat::Svg, MOON_SVG.to_vec())),
            icon_eye: Arc::new(Image::from_bytes(ImageFormat::Svg, EYE_SVG.to_vec())),
            icon_eye_off: Arc::new(Image::from_bytes(ImageFormat::Svg, EYE_OFF_SVG.to_vec())),
            icon_add: Arc::new(Image::from_bytes(ImageFormat::Svg, ADD_USER_SVG.to_vec())),
            icon_gear: Arc::new(Image::from_bytes(ImageFormat::Svg, GEAR_SVG.to_vec())),
            icon_send: Arc::new(Image::from_bytes(ImageFormat::Svg, SEND_SVG.to_vec())),
            icon_send_dark: Arc::new(Image::from_bytes(ImageFormat::Svg, SEND_DARK_SVG.to_vec())),
            icon_edit: Arc::new(Image::from_bytes(ImageFormat::Svg, EDIT_SVG.to_vec())),
            icon_delete: Arc::new(Image::from_bytes(ImageFormat::Svg, DELETE_SVG.to_vec())),
            icon_check: Arc::new(Image::from_bytes(ImageFormat::Svg, CHECK_SVG.to_vec())),
            icon_reset: Arc::new(Image::from_bytes(ImageFormat::Svg, RESET_SVG.to_vec())),
            icon_close: Arc::new(Image::from_bytes(ImageFormat::Svg, CLOSE_SVG.to_vec())),
            icon_keyboard: Arc::new(Image::from_bytes(ImageFormat::Svg, KEYBOARD_SVG.to_vec())),
            icon_clock: Arc::new(Image::from_bytes(ImageFormat::Svg, CLOCK_SVG.to_vec())),
            icon_key: Arc::new(Image::from_bytes(ImageFormat::Svg, KEY_SVG.to_vec())),
            icon_info: Arc::new(Image::from_bytes(ImageFormat::Svg, INFO_SVG.to_vec())),
            modal: Modal::None,
            settings_tab: SettingsTab::Input,
            editing_index: None,
            acct_server: ServerType::Highrate,
            show_acc_pw: false,
            hide_accounts: false,
            confirm_delete_index: None,
            failed_unlocks: 0,
            cooldown_until: None,
            last_client_refresh: Instant::now(),
            last_activity: Instant::now(),
            layout_dirty_at: None,
            status: None,
            focus_handle: cx.focus_handle(),
            _subs: subs,
        };

        app.apply_settings_to_system();
        app.sync_hotkeys();
        app.focus_master(window, cx);

        // Background tick: Win32 events, client memory polling, hotkey capture, auto-lock.
        let weak_self = cx.entity().downgrade();
        window
            .spawn(cx, async move |cx| loop {
                cx.background_executor()
                    .timer(Duration::from_millis(TICK_MS))
                    .await;
                let Ok(keep_going) = cx.update(|window, cx| {
                    let Some(entity) = weak_self.upgrade() else {
                        return false;
                    };
                    entity.update(cx, |this, cx| this.on_tick(window, cx));
                    true
                }) else {
                    break;
                };
                if !keep_going {
                    break;
                }
            })
            .detach();

        app
    }

    // ------------------------------------------------------------------ helpers

    fn pal(&self) -> ThemePalette {
        ThemePalette::get(self.settings.dark_theme)
    }

    fn flash_status(&mut self, text: impl Into<String>, color: Hsla) {
        self.status = Some(StatusMessage {
            text: text.into(),
            color,
            expiry: Instant::now() + Duration::from_secs(4),
        });
    }

    fn apply_settings_to_system(&self) {
        if self.hwnd_raw != 0 {
            win_bridge::apply_titlebar_dark_mode(self.hwnd_raw, self.settings.dark_theme);
            win_bridge::set_window_display_affinity(self.hwnd_raw, self.settings.hide_from_capture);
        }
    }

    fn save_settings(&mut self) {
        let _ = config::save_settings(&self.settings_path, &self.settings);
        if self.vault.is_unlocked() {
            self.vault.set_settings(self.settings.to_vault_settings());
            let _ = self.vault.save();
        }
    }

    fn flush_layout_if_dirty(&mut self, force: bool) {
        let should_save = match self.layout_dirty_at {
            Some(_) if force => true,
            Some(t) if t.elapsed() >= Duration::from_millis(200) => true,
            _ => false,
        };
        if should_save {
            self.layout_dirty_at = None;
            let _ = config::save_settings(&self.settings_path, &self.settings);
        }
    }

    fn touch_activity(&mut self) {
        self.last_activity = Instant::now();
    }

    fn focus_master(&self, window: &mut Window, cx: &mut Context<Self>) {
        let m = self.master_input.clone();
        m.update(cx, |s, cx| s.focus(window, cx));
    }

    fn clear_input(input: &Entity<InputState>, window: &mut Window, cx: &mut Context<Self>) {
        input.update(cx, |s, cx| s.set_value("", window, cx));
    }

    fn read_input(input: &Entity<InputState>, cx: &App) -> String {
        input.read(cx).value().to_string()
    }

    fn wipe_all_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for i in [
            self.master_input.clone(),
            self.master_confirm_input.clone(),
            self.cm_cur_input.clone(),
            self.cm_new_input.clone(),
            self.cm_confirm_input.clone(),
            self.acct_label_input.clone(),
            self.acct_user_input.clone(),
            self.acct_pw_input.clone(),
        ] {
            Self::clear_input(&i, window, cx);
        }
        self.show_acc_pw = false;
    }

    /// Accounts in the order shown in the table: grouped by server (`HR` then `MR` by default,
    /// reversible via the Server header) and sorted within each group by `sort_column` / `sort_ascending`.
    fn display_order(&self) -> Vec<usize> {
        let accounts = self.vault.accounts();
        let mut order: Vec<usize> = (0..accounts.len()).collect();
        let col = self.settings.sort_column;
        let asc = self.settings.sort_ascending;
        let hr_first = self.settings.server_hr_first;
        fn srv_rank(s: &ServerType, hr_first: bool) -> (u8, &str) {
            match s {
                ServerType::Highrate => (if hr_first { 0 } else { 1 }, "HR"),
                ServerType::Midrate => (if hr_first { 1 } else { 0 }, "MR"),
                ServerType::Other(id) => (2, id.as_str()),
            }
        }
        order.sort_by(|&ai, &bi| {
            let a = &accounts[ai];
            let b = &accounts[bi];
            srv_rank(&a.server, hr_first)
                .cmp(&srv_rank(&b.server, hr_first))
                .then_with(|| {
                let ord = match col {
                    SortColumn::Label => cmp_nocase(&a.label, &b.label)
                        .then_with(|| cmp_nocase(&a.username, &b.username)),
                    SortColumn::Username => cmp_nocase(&a.username, &b.username)
                        .then_with(|| cmp_nocase(&a.label, &b.label)),
                };
                if asc {
                    ord
                } else {
                    ord.reverse()
                }
            })
        });
        order
    }

    fn account_title(acc: &Account) -> String {
        if acc.label.is_empty() {
            acc.username.clone()
        } else {
            format!("{} ({})", acc.label, acc.username)
        }
    }

    // ------------------------------------------------------------------ hotkeys

    /// Registers every configured global hotkey with the OS. While capturing a new binding all
    /// hotkeys are released so the pressed combo can't trigger an action.
    fn sync_hotkeys(&self) {
        let mut b: Vec<HotkeyBinding> = Vec::new();
        if self.capture.is_none() {
            if self.login_hotkey().is_set() {
                b.push(HotkeyBinding {
                    id: HK_LOGIN,
                    mods: self.settings.hotkey_mods,
                    vk: self.settings.hotkey_vk,
                });
            }
            if self.settings.next_account_hotkey.is_set() {
                b.push(HotkeyBinding {
                    id: HK_NEXT_ACCOUNT,
                    mods: self.settings.next_account_hotkey.mods,
                    vk: self.settings.next_account_hotkey.vk,
                });
            }
            if self.settings.prev_account_hotkey.is_set() {
                b.push(HotkeyBinding {
                    id: HK_PREV_ACCOUNT,
                    mods: self.settings.prev_account_hotkey.mods,
                    vk: self.settings.prev_account_hotkey.vk,
                });
            }
            if self.vault.is_unlocked() {
                for (i, a) in self.vault.accounts().iter().enumerate() {
                    if a.hotkey.is_set() {
                        b.push(HotkeyBinding {
                            id: HK_ACCOUNT_BASE + i as i32,
                            mods: a.hotkey.mods,
                            vk: a.hotkey.vk,
                        });
                    }
                }
            }
        }
        self.bridge.set_hotkeys(b);
    }

    fn login_hotkey(&self) -> Hotkey {
        Hotkey::new(self.settings.hotkey_mods, self.settings.hotkey_vk)
    }

    fn hotkey_for(&self, target: CaptureTarget) -> Hotkey {
        match target {
            CaptureTarget::Login => self.login_hotkey(),
            CaptureTarget::NextAccount => self.settings.next_account_hotkey,
            CaptureTarget::PrevAccount => self.settings.prev_account_hotkey,
            CaptureTarget::Account(i) => self
                .vault
                .accounts()
                .get(i)
                .map(|a| a.hotkey)
                .unwrap_or(Hotkey::NONE),
        }
    }

    /// Name of whichever binding already uses `hk` (ignoring `except`), for conflict messages.
    fn hotkey_owner(&self, hk: Hotkey, except: CaptureTarget) -> Option<String> {
        if !hk.is_set() {
            return None;
        }
        let mut owners: Vec<(CaptureTarget, String)> = vec![
            (CaptureTarget::Login, "the login hotkey".to_owned()),
            (CaptureTarget::NextAccount, "\"Next account\"".to_owned()),
            (CaptureTarget::PrevAccount, "\"Previous account\"".to_owned()),
        ];
        if self.vault.is_unlocked() {
            for (i, a) in self.vault.accounts().iter().enumerate() {
                owners.push((CaptureTarget::Account(i), Self::account_title(a)));
            }
        }
        owners
            .into_iter()
            .find(|(t, _)| *t != except && self.hotkey_for(*t) == hk)
            .map(|(_, name)| name)
    }

    fn begin_capture(&mut self, target: CaptureTarget) {
        self.capture = Some(target);
        self.sync_hotkeys();
    }

    fn end_capture(&mut self) {
        self.capture = None;
        self.sync_hotkeys();
    }

    fn assign_hotkey(&mut self, target: CaptureTarget, hk: Hotkey) {
        match target {
            CaptureTarget::Login => {
                self.settings.hotkey_mods = hk.mods;
                self.settings.hotkey_vk = hk.vk;
            }
            CaptureTarget::NextAccount => self.settings.next_account_hotkey = hk,
            CaptureTarget::PrevAccount => self.settings.prev_account_hotkey = hk,
            CaptureTarget::Account(i) => {
                if let Some(a) = self.vault.accounts_mut().get_mut(i) {
                    a.hotkey = hk;
                }
            }
        }
        self.save_settings();
        if matches!(target, CaptureTarget::Account(_)) && self.vault.is_unlocked() {
            let _ = self.vault.save();
        }
        self.sync_hotkeys();
    }

    fn poll_capture(&mut self) {
        let Some(target) = self.capture else {
            return;
        };
        let pal = self.pal();
        match win_bridge::poll_hotkey_capture() {
            HotkeyCapture::Waiting => {}
            HotkeyCapture::Cancelled => self.end_capture(),
            HotkeyCapture::Captured { mods, vk } => {
                let hk = Hotkey::new(mods, vk);
                if let Some(owner) = self.hotkey_owner(hk, target) {
                    self.flash_status(
                        format!(
                            "{} is already used by {owner}",
                            win_bridge::format_hotkey(hk.mods, hk.vk)
                        ),
                        pal.amber,
                    );
                    self.end_capture();
                } else {
                    self.capture = None;
                    self.assign_hotkey(target, hk);
                    self.flash_status(
                        format!("Hotkey set: {}", win_bridge::format_hotkey(hk.mods, hk.vk)),
                        pal.green,
                    );
                }
            }
        }
    }

    fn clear_hotkey(&mut self, target: CaptureTarget) {
        self.assign_hotkey(target, Hotkey::NONE);
    }

    fn on_hotkey_id(&mut self, id: i32) {
        match id {
            HK_LOGIN => self.on_login_hotkey(),
            HK_NEXT_ACCOUNT => self.cycle_active(1),
            HK_PREV_ACCOUNT => self.cycle_active(-1),
            id if id >= HK_ACCOUNT_BASE => self.fire_account((id - HK_ACCOUNT_BASE) as usize),
            _ => {}
        }
    }

    /// Moves the active account forward/backward through the displayed order, wrapping around.
    fn cycle_active(&mut self, step: i32) {
        self.touch_activity();
        let pal = self.pal();
        if !self.vault.is_unlocked() {
            self.flash_status("Hotkey ignored: vault is locked", pal.amber);
            return;
        }
        let order = self.display_order();
        if order.is_empty() {
            self.flash_status("Hotkey ignored: no accounts saved", pal.amber);
            return;
        }
        let next = next_in_cycle(&order, self.vault.active_index(), step);
        self.vault.set_active_index(next as i32);
        let _ = self.vault.save();
        let title = Self::account_title(&self.vault.accounts()[next]);
        let tag = self.vault.accounts()[next].server.id().to_owned();
        self.flash_status(format!("Active account: {title} [{tag}]"), pal.accent);
    }

    /// Per-account hotkey: selects the account and fires its login.
    fn fire_account(&mut self, idx: usize) {
        self.touch_activity();
        let pal = self.pal();
        if !self.vault.is_unlocked() {
            self.flash_status("Hotkey ignored: vault is locked", pal.amber);
            return;
        }
        if idx >= self.vault.accounts().len() {
            return;
        }
        self.vault.set_active_index(idx as i32);
        let _ = self.vault.save();
        self.run_login_for(idx, true);
    }

    fn on_login_hotkey(&mut self) {
        self.touch_activity();
        let pal = self.pal();
        if !self.vault.is_unlocked() {
            self.flash_status("Hotkey ignored: vault is locked", pal.amber);
            return;
        }
        if self.vault.accounts().is_empty() {
            self.flash_status("Hotkey ignored: no accounts saved", pal.amber);
            return;
        }
        let mut active_idx = self.vault.active_index();
        if active_idx < 0 || active_idx as usize >= self.vault.accounts().len() {
            active_idx = 0;
        }
        self.run_login_for(active_idx as usize, true);
    }

    // ------------------------------------------------------------------ login

    /// Finds the client for `account_idx` and types its credentials.
    /// `via_hotkey`: target the focused client (global hotkey); otherwise the first login client
    /// of the account's server (Send button).
    fn run_login_for(&mut self, account_idx: usize, via_hotkey: bool) {
        let pal = self.pal();
        let Some(acc) = self.vault.accounts().get(account_idx) else {
            return;
        };
        let server = acc.server.clone();
        let server_label = server.label();

        if self.typer.is_busy() {
            self.flash_status("Already typing, please wait...", pal.amber);
            return;
        }

        self.monitor.refresh();
        self.last_client_refresh = Instant::now();

        let target: Option<ClientInfo> = if via_hotkey {
            let fg_pid = win_bridge::get_foreground_pid();
            let mut t = self.monitor.find_by_pid(fg_pid).cloned();
            // Convenience: unfocused + PostMessage + exactly one matching client at login.
            if t.is_none() && self.settings.input_method == InputMethod::PostMessage {
                let login: Vec<&ClientInfo> = self
                    .monitor
                    .clients()
                    .iter()
                    .filter(|c| {
                        c.server == server && c.state == ClientState::AtLogin && c.hwnd_raw != 0
                    })
                    .collect();
                if login.len() == 1 {
                    t = Some(login[0].clone());
                }
            }
            t
        } else {
            self.monitor
                .clients()
                .iter()
                .find(|c| c.server == server && c.state == ClientState::AtLogin && c.hwnd_raw != 0)
                .cloned()
        };

        let Some(target) = target.filter(|t| t.hwnd_raw != 0) else {
            let msg = if via_hotkey {
                format!("Focus a {server_label} client at the login screen first")
            } else {
                format!("No {server_label} client at the login screen")
            };
            self.flash_status(msg, pal.amber);
            return;
        };

        self.dispatch_login_to_client(account_idx, &target, !via_hotkey);
    }

    fn dispatch_login_to_client(
        &mut self,
        account_idx: usize,
        target: &ClientInfo,
        activate_window: bool,
    ) {
        let pal = self.pal();
        let Some(acc) = self.vault.accounts().get(account_idx) else {
            return;
        };

        if acc.server != target.server {
            let msg = format!(
                "Blocked: account is {} but that client is {}",
                acc.server.label(),
                target.server.label()
            );
            self.flash_status(msg, pal.amber);
            return;
        }
        let Some(profile) = self.monitor.profile_for(&target.server) else {
            self.flash_status("Blocked: this server type is not supported by this build", pal.amber);
            return;
        };

        match target.state {
            ClientState::InGame => {
                let who = if target.char_name.is_empty() {
                    String::new()
                } else {
                    format!(" ({})", target.char_name)
                };
                self.flash_status(format!("Blocked: client is already in-game{who}"), pal.amber);
                return;
            }
            ClientState::Unmapped => {
                let msg = format!(
                    "Blocked: {} memory is not mapped yet - login typing is disabled for it",
                    target.server.label()
                );
                self.flash_status(msg, pal.amber);
                return;
            }
            ClientState::NoAccess => {
                self.flash_status("Blocked: cannot read client memory (run as Administrator)", pal.amber);
                return;
            }
            ClientState::AtLogin => {}
        }
        if target.hwnd_raw == 0 {
            self.flash_status("Blocked: client window not found", pal.amber);
            return;
        }

        if (activate_window || self.settings.input_method == InputMethod::SendInput)
            && win_bridge::get_foreground_hwnd_raw() != target.hwnd_raw
        {
            win_bridge::set_foreground_window(target.hwnd_raw);
        }

        let Ok(pw) = acc.password.reveal() else {
            self.flash_status("Failed to decrypt account password in memory", pal.red);
            return;
        };
        let who = Self::account_title(acc);

        let job = TyperJob {
            hwnd_raw: target.hwnd_raw,
            target_pid: target.pid,
            expected_exe: profile.process_name,
            username: acc.username.clone(),
            password: pw,
            sequence: self.settings.sequence,
            current_focus: target.login_focus,
            clear_id_field: self.settings.clear_id_field,
            press_enter: self.settings.press_enter,
            method: self.settings.input_method,
            key_delay_ms: self.settings.key_delay_ms,
            enter_delay_ms: self.settings.enter_delay_ms,
            tab_delay_ms: self.settings.tab_delay_ms,
            clear_delay_ms: self.settings.clear_delay_ms,
            key_hold_ms: self.settings.key_hold_ms,
        };

        if self.typer.start(job) {
            self.flash_status(format!("Sent login for {who} -> PID {}", target.pid), pal.green);
        }
    }

    // ------------------------------------------------------------------ vault flow

    fn try_create_vault(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let pal = self.pal();
        let mut p1 = Self::read_input(&self.master_input, cx);
        let mut p2 = Self::read_input(&self.master_confirm_input, cx);
        let result = if p1.len() < 8 {
            Err("Master password must be at least 8 characters")
        } else if p1 != p2 {
            Err("Passwords do not match")
        } else {
            Ok(())
        };
        match result {
            Err(msg) => self.flash_status(msg, pal.red),
            Ok(()) => match SecureBytes::from_slice(p1.as_bytes()) {
                Err(_) => self.flash_status("Memory allocation failure", pal.red),
                Ok(secure) => {
                    self.wipe_all_inputs(window, cx);
                    match self
                        .vault
                        .create(secure.as_slice(), self.settings.to_vault_settings())
                    {
                        Ok(()) => {
                            self.touch_activity();
                            self.hide_accounts = self.settings.auto_hide_seconds > 0;
                            self.sync_hotkeys();
                            self.focus_handle.focus(window, cx);
                            self.flash_status("Encrypted vault created", pal.green);
                        }
                        Err(e) => self.flash_status(e.as_str(), pal.red),
                    }
                }
            },
        }
        wipe_string(&mut p1);
        wipe_string(&mut p2);
        cx.notify();
    }

    fn try_unlock(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let pal = self.pal();
        if self.cooldown_until.is_some_and(|t| Instant::now() < t) {
            return;
        }
        let mut pw = Self::read_input(&self.master_input, cx);
        let Ok(master) = SecureBytes::from_slice(pw.as_bytes()) else {
            wipe_string(&mut pw);
            self.flash_status("Memory allocation failure", pal.red);
            return;
        };
        wipe_string(&mut pw);
        Self::clear_input(&self.master_input.clone(), window, cx);

        match self.vault.unlock(master.as_slice()) {
            Ok(()) => {
                self.failed_unlocks = 0;
                self.cooldown_until = None;
                self.touch_activity();
                self.hide_accounts = self.settings.auto_hide_seconds > 0;
                if self.vault.has_loaded_settings() {
                    let vs: VaultSettings = self.vault.settings().clone();
                    self.settings.from_vault_settings(&vs);
                    self.apply_settings_to_system();
                    self.sync_sliders_from_settings(window, cx);
                }
                self.sync_hotkeys();
                self.focus_handle.focus(window, cx);
                self.flash_status("Vault unlocked", pal.green);
            }
            Err(e) => {
                self.failed_unlocks += 1;
                if self.failed_unlocks >= 3 {
                    let exp = (self.failed_unlocks - 2).min(5);
                    let delay_sec = (1u64 << exp).min(30);
                    self.cooldown_until = Some(Instant::now() + Duration::from_secs(delay_sec));
                }
                self.focus_master(window, cx);
                self.flash_status(e.as_str(), pal.red);
            }
        }
        cx.notify();
    }

    fn lock_vault(&mut self, reason: Option<&str>, window: &mut Window, cx: &mut Context<Self>) {
        self.modal = Modal::None;
        self.editing_index = None;
        self.confirm_delete_index = None;
        if self.capture.is_some() {
            self.capture = None;
        }
        self.wipe_all_inputs(window, cx);
        self.hide_accounts = false;
        self.vault.lock();
        self.sync_hotkeys();
        self.focus_master(window, cx);
        if let Some(msg) = reason {
            let c = self.pal().amber;
            self.flash_status(msg, c);
        }
        cx.notify();
    }

    fn check_auto_lock(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.vault.is_unlocked() || self.settings.auto_lock_minutes <= 0 {
            return;
        }
        let limit = Duration::from_secs(self.settings.auto_lock_minutes as u64 * 60);
        if self.last_activity.elapsed() >= limit {
            self.lock_vault(Some("Vault auto-locked due to inactivity"), window, cx);
        }
    }

    fn try_change_master(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let pal = self.pal();
        let mut cur = Self::read_input(&self.cm_cur_input, cx);
        let mut new1 = Self::read_input(&self.cm_new_input, cx);
        let mut new2 = Self::read_input(&self.cm_confirm_input, cx);

        if new1.len() < 8 {
            self.flash_status("New master password must be at least 8 characters", pal.red);
        } else if new1 != new2 {
            self.flash_status("New passwords do not match", pal.red);
        } else {
            let c = SecureBytes::from_slice(cur.as_bytes());
            let n = SecureBytes::from_slice(new1.as_bytes());
            self.wipe_all_inputs(window, cx);
            match (c, n) {
                (Ok(c_sec), Ok(n_sec)) => {
                    match self
                        .vault
                        .change_master_password(c_sec.as_slice(), n_sec.as_slice())
                    {
                        Ok(()) => {
                            self.modal = Modal::None;
                            self.flash_status("Master password updated & vault re-encrypted", pal.green);
                        }
                        Err(e) => self.flash_status(e.as_str(), pal.red),
                    }
                }
                _ => self.flash_status("Memory allocation failure", pal.red),
            }
        }
        wipe_string(&mut cur);
        wipe_string(&mut new1);
        wipe_string(&mut new2);
        cx.notify();
    }

    // ------------------------------------------------------------------ accounts

    fn open_add_account_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.wipe_all_inputs(window, cx);
        self.modal = Modal::Account;
        self.editing_index = None;
        self.confirm_delete_index = None;
        self.acct_server = ServerType::Highrate;
        let l = self.acct_label_input.clone();
        l.update(cx, |s, cx| s.focus(window, cx));
        cx.notify();
    }

    fn open_edit_account_form(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(acc) = self.vault.accounts().get(index) else {
            return;
        };
        let label = acc.label.clone();
        let username = acc.username.clone();
        let server = acc.server.clone();
        let Ok(pw) = acc.password.reveal() else {
            let red = self.pal().red;
            self.flash_status("Failed to decrypt password in memory", red);
            return;
        };
        let pw_str = std::str::from_utf8(pw.as_slice()).unwrap_or("").to_owned();

        self.wipe_all_inputs(window, cx);
        self.modal = Modal::Account;
        self.editing_index = Some(index);
        self.confirm_delete_index = None;
        self.acct_server = server;
        self.acct_label_input
            .update(cx, |s, cx| s.set_value(label, window, cx));
        self.acct_user_input
            .update(cx, |s, cx| s.set_value(username, window, cx));
        self.acct_pw_input
            .update(cx, |s, cx| s.set_value(pw_str, window, cx));
        let l = self.acct_label_input.clone();
        l.update(cx, |s, cx| s.focus(window, cx));
        cx.notify();
    }

    fn submit_account_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.modal != Modal::Account {
            return;
        }
        let pal = self.pal();
        let label = Self::read_input(&self.acct_label_input, cx);
        let username = Self::read_input(&self.acct_user_input, cx);
        let mut password = Self::read_input(&self.acct_pw_input, cx);

        if username.is_empty() {
            self.flash_status("Username cannot be empty", pal.red);
        } else if password.is_empty() {
            self.flash_status("Password cannot be empty", pal.red);
        } else {
            match ProtectedSecret::from_slice(password.as_bytes()) {
                Err(_) => {
                    self.flash_status("Failed to securely protect password in memory", pal.red)
                }
                Ok(protected_pw) => {
                    let existing_hotkey = self
                        .editing_index
                        .and_then(|i| self.vault.accounts().get(i))
                        .map(|a| a.hotkey)
                        .unwrap_or(Hotkey::NONE);
                    let acc = Account {
                        label,
                        username,
                        password: protected_pw,
                        server: self.acct_server.clone(),
                        hotkey: existing_hotkey,
                    };
                    match self.editing_index {
                        None => {
                            self.vault.accounts_mut().push(acc);
                            if self.vault.active_index() < 0 {
                                let idx = self.vault.accounts().len() as i32 - 1;
                                self.vault.set_active_index(idx);
                            }
                        }
                        Some(idx) if idx < self.vault.accounts().len() => {
                            self.vault.accounts_mut()[idx] = acc;
                        }
                        _ => {}
                    }
                    self.vault.normalize_active();
                    self.modal = Modal::None;
                    self.wipe_all_inputs(window, cx);
                    match self.vault.save() {
                        Ok(()) => self.flash_status("Account saved & encrypted", pal.green),
                        Err(e) => self.flash_status(e.as_str(), pal.red),
                    }
                    self.sync_hotkeys();
                }
            }
        }
        password.zeroize();
        cx.notify();
    }

    fn delete_account(&mut self, idx: usize) {
        let pal = self.pal();
        if idx >= self.vault.accounts().len() {
            return;
        }
        self.vault.accounts_mut().remove(idx); // Account Drop zeroizes label, user, password
        let cur_active = self.vault.active_index();
        if cur_active == idx as i32 {
            self.vault.set_active_index(0);
        } else if cur_active > idx as i32 {
            self.vault.set_active_index(cur_active - 1);
        }
        self.vault.normalize_active();
        self.confirm_delete_index = None;
        let _ = self.vault.save();
        self.sync_hotkeys(); // account indices shifted
        self.flash_status("Account deleted", pal.amber);
    }

    fn select_account(&mut self, idx: usize) {
        if idx < self.vault.accounts().len() {
            self.vault.set_active_index(idx as i32);
            let _ = self.vault.save();
        }
    }

    fn step_active(&mut self, step: i32) {
        let order = self.display_order();
        if order.is_empty() {
            return;
        }
        let next = next_in_cycle(&order, self.vault.active_index(), step);
        self.vault.set_active_index(next as i32);
        let _ = self.vault.save();
    }

    fn toggle_sort(&mut self, col: SortColumn) {
        if self.settings.sort_column == col {
            self.settings.sort_ascending = !self.settings.sort_ascending;
        } else {
            self.settings.sort_column = col;
            self.settings.sort_ascending = true;
        }
        self.save_settings();
    }

    fn sync_sliders_from_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let s = self.settings.clone();
        let pairs = [
            (self.sl_key.clone(), s.key_delay_ms as f32),
            (self.sl_enter.clone(), s.enter_delay_ms as f32),
            (self.sl_tab.clone(), s.tab_delay_ms as f32),
            (self.sl_clear.clone(), s.clear_delay_ms as f32),
            (self.sl_hold.clone(), s.key_hold_ms as f32),
            (self.sl_autolock.clone(), s.auto_lock_minutes.max(1) as f32),
            (
                self.sl_autohide.clone(),
                if s.auto_hide_seconds > 0 {
                    s.auto_hide_seconds as f32
                } else {
                    30.0
                },
            ),
        ];
        for (sl, v) in pairs {
            sl.update(cx, |st, cx| st.set_value(v, window, cx));
        }
    }

    // ------------------------------------------------------------------ tick

    fn on_tick(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut dirty = false;

        while let Ok(ev) = self.win_rx.try_recv() {
            dirty = true;
            match ev {
                WinEvent::HotkeyPressed(id) => self.on_hotkey_id(id),
                WinEvent::SessionLocked => {
                    self.lock_vault(Some("Vault locked (Windows session locked)"), window, cx);
                }
                WinEvent::HotkeyStatus { id, ok } => {
                    self.hk_status.insert(id, ok);
                }
            }
        }

        if self.capture.is_some() {
            self.poll_capture();
            dirty = true;
        }

        if self.last_client_refresh.elapsed() >= Duration::from_millis(500) {
            self.monitor.refresh();
            self.last_client_refresh = Instant::now();
            dirty = true;
        }

        self.check_auto_lock(window, cx);
        self.flush_layout_if_dirty(false);

        if self.vault.is_unlocked()
            && self.settings.auto_hide_seconds > 0
            && !self.hide_accounts
            && (!window.is_window_active()
                || self.last_activity.elapsed()
                    >= Duration::from_secs(self.settings.auto_hide_seconds as u64))
        {
            self.hide_accounts = true;
            dirty = true;
        }

        if self.cooldown_until.is_some() {
            if self.cooldown_until.is_some_and(|t| Instant::now() >= t) {
                self.cooldown_until = None;
            }
            dirty = true;
        }
        if self
            .status
            .as_ref()
            .is_some_and(|s| Instant::now() >= s.expiry)
        {
            self.status = None;
            dirty = true;
        }

        if dirty {
            cx.notify();
        }
    }
}

fn next_in_cycle(order: &[usize], active: i32, step: i32) -> usize {
    debug_assert!(!order.is_empty());
    let n = order.len() as i32;
    let pos = order.iter().position(|&i| i as i32 == active);
    let next_pos = match pos {
        Some(p) => (p as i32 + step).rem_euclid(n),
        None => {
            if step >= 0 {
                0
            } else {
                n - 1
            }
        }
    };
    order[next_pos as usize]
}

// ======================================================================================
// Rendering
// ======================================================================================

fn target_hotkey_id(target: CaptureTarget) -> i32 {
    match target {
        CaptureTarget::Login => HK_LOGIN,
        CaptureTarget::NextAccount => HK_NEXT_ACCOUNT,
        CaptureTarget::PrevAccount => HK_PREV_ACCOUNT,
        CaptureTarget::Account(i) => HK_ACCOUNT_BASE + i as i32,
    }
}

fn server_color(server: &ServerType, pal: ThemePalette) -> Hsla {
    match server {
        ServerType::Highrate => pal.map_lime,
        ServerType::Midrate => theme::hex(if pal.dark { 0xF43F5E } else { 0xE11D48 }),
        ServerType::Other(_) => pal.muted,
    }
}

/// Button with a pointing-hand cursor by default.
fn btn(id: impl Into<ElementId>) -> Button {
    Button::new(id).cursor_pointer()
}

/// Small rounded tag, e.g. the HR / MR server badge.
fn badge(text: impl Into<String>, color: Hsla) -> impl IntoElement {
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .text_center()
        .px(px(6.0))
        .py(px(2.0))
        .rounded(px(4.0))
        .border_1()
        .border_color(with_alpha(color, 0.55))
        .bg(with_alpha(color, 0.14))
        .text_color(color)
        .text_xs()
        .line_height(px(12.0))
        .font_weight(FontWeight::BOLD)
        .child(text.into())
}

fn section_title(text: &str, pal: ThemePalette) -> impl IntoElement {
    div()
        .text_color(pal.accent)
        .font_weight(FontWeight::SEMIBOLD)
        .child(text.to_owned())
}

fn card(pal: ThemePalette) -> gpui_kit::Div {
    div()
        .bg(pal.surface)
        .border_1()
        .border_color(pal.border)
        .rounded(px(8.0))
        .p(px(12.0))
}

fn field(label: &str, input: &Entity<InputState>, pal: ThemePalette) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(div().text_sm().text_color(pal.subtle).child(label.to_owned()))
        .child(Input::new(input))
}

impl ORLoginApp {
    fn on_escape(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.capture.is_some() {
            self.end_capture();
        } else if self.modal != Modal::None {
            self.close_modal(window, cx);
        }
        cx.notify();
    }

    fn close_modal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(self.modal, Modal::Account | Modal::Settings) {
            self.wipe_all_inputs(window, cx);
        }
        self.modal = Modal::None;
        self.editing_index = None;
        if self.vault.is_unlocked() {
            self.focus_handle.focus(window, cx);
        }
        cx.notify();
    }

    fn client_dot(&self, cl: &ClientInfo, pal: ThemePalette) -> (Hsla, String) {
        match cl.state {
            ClientState::NoAccess => (pal.red, "No access - run as Administrator".to_owned()),
            ClientState::Unmapped => (pal.muted, "Memory not mapped yet (typing disabled)".to_owned()),
            ClientState::AtLogin => {
                let s = match cl.login_focus {
                    LoginFieldFocus::UserId => "At login (User ID)",
                    LoginFieldFocus::Password => "At login (Password)",
                    LoginFieldFocus::Unknown => "At login",
                };
                (pal.amber, s.to_owned())
            }
            ClientState::InGame => {
                let s = if !cl.char_name.is_empty() {
                    if !cl.map.is_empty() {
                        format!("Logged in: {} @ {}", cl.char_name, cl.map)
                    } else {
                        format!("Logged in: {}", cl.char_name)
                    }
                } else {
                    "Logged in".to_owned()
                };
                (pal.green, s)
            }
        }
    }

    // ---------------------------------------------------------------- header / status

    fn render_header(&self, pal: ThemePalette, cx: &mut Context<Self>) -> impl IntoElement {
        let unlocked = self.vault.is_unlocked();
        let login_hk = self.login_hotkey();
        let hk_ok = self.hk_status.get(&HK_LOGIN).copied().unwrap_or(true);

        let left = div()
            .id("hdr-brand")
            .flex()
            .items_center()
            .gap(px(10.0))
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| {
                this.modal = Modal::About;
                cx.notify();
            }))
            .child(img(self.logo.clone()).size(px(48.0)).object_fit(ObjectFit::Contain))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_color(pal.text)
                            .font_weight(FontWeight::BOLD)
                            .text_lg()
                            .child("OSRO Login Helper"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(pal.subtle)
                            .child("Encrypted account vault"),
                    ),
            )
            .child(badge(VERSION_LABEL, pal.accent));

        let right = div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .when(unlocked, |d| {
                d.child(
                    div()
                        .id("hdr-login-hk")
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .mr(px(6.0))
                        .px(px(6.0))
                        .py(px(3.0))
                        .rounded(px(5.0))
                        .cursor_pointer()
                        .hover(|s| s.bg(pal.panel_hover))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.modal = Modal::Hotkeys;
                            cx.notify();
                        }))
                        .child(div().text_sm().text_color(pal.subtle).child("Login hotkey"))
                        .child(badge(
                            if login_hk.is_set() {
                                win_bridge::format_hotkey(login_hk.mods, login_hk.vk)
                            } else {
                                "None".to_owned()
                            },
                            if !login_hk.is_set() {
                                pal.muted
                            } else if hk_ok {
                                pal.accent
                            } else {
                                pal.red
                            },
                        ))
                        .when(login_hk.is_set() && !hk_ok, |d| {
                            d.child(div().text_xs().text_color(pal.red).child("(in use)"))
                        }),
                )
                .child(div().w(px(1.0)).h(px(18.0)).mr(px(4.0)).bg(pal.border))
                .child(
                    btn("hdr-hotkeys")
                        .with_size(Size::Small)
                        .label("Hotkeys")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.modal = Modal::Hotkeys;
                            cx.notify();
                        })),
                )
                .child(
                    btn("hdr-settings")
                        .with_size(Size::Small)
                        .child(img(self.icon_gear.clone()).size(px(14.0)).object_fit(ObjectFit::Contain))
                        .label("Settings")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.modal = Modal::Settings;
                            cx.notify();
                        })),
                )
                .child(
                    btn("hdr-lock")
                        .with_size(Size::Small)
                        .outline()
                        .tooltip("Lock Vault")
                        .child(img(self.icon_lock.clone()).size(px(15.0)).object_fit(ObjectFit::Contain))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.lock_vault(Some("Vault locked"), window, cx);
                        })),
                )
            })
            .child(
                btn("hdr-theme")
                    .with_size(Size::Small)
                    .outline()
                    .tooltip(if self.settings.dark_theme {
                        "Switch to Light Theme"
                    } else {
                        "Switch to Dark Theme"
                    })
                    .child(
                        img(if self.settings.dark_theme {
                            self.icon_sun.clone()
                        } else {
                            self.icon_moon.clone()
                        })
                        .size(px(15.0))
                        .object_fit(ObjectFit::Contain),
                    )
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.settings.dark_theme = !this.settings.dark_theme;
                        theme::apply_gpui_theme(this.settings.dark_theme, DEFAULT_UI_FONT_SIZE, cx);
                        theme::apply_ui_font_size(DEFAULT_UI_FONT_SIZE, Some(window), cx);
                        this.apply_settings_to_system();
                        this.save_settings();
                        cx.notify();
                    })),
            );

        div()
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.0))
            .px(px(14.0))
            .py(px(10.0))
            .bg(header_gradient(pal))
            .border_b_1()
            .border_color(pal.border)
            .child(left)
            .child(right)
    }

    fn render_status_bar(&self, pal: ThemePalette) -> impl IntoElement {
        let (text, color) = match &self.status {
            Some(st) if Instant::now() < st.expiry => (st.text.clone(), st.color),
            _ => {
                let mode = if storage::is_portable_mode() { " - Portable" } else { "" };
                if self.vault.is_unlocked() {
                    (format!("Vault unlocked (AES-256-GCM){mode}"), pal.green)
                } else {
                    (format!("Vault locked{mode}"), pal.muted)
                }
            }
        };
        div()
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .px(px(14.0))
            .py(px(5.0))
            .bg(pal.panel)
            .border_t_1()
            .border_color(pal.border)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(7.0))
                    .child(div().size(px(8.0)).rounded_full().bg(color))
                    .child(div().text_sm().text_color(color).child(text)),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(pal.muted)
                    .child(format!("ORLogin {VERSION_LABEL}")),
            )
    }

    // ---------------------------------------------------------------- lock screens

    fn render_create_vault(&self, pal: ThemePalette, cx: &mut Context<Self>) -> AnyElement {
        let pw = Self::read_input(&self.master_input, cx);
        let (strength, strength_label) = estimate_strength(&pw);
        let bar_color = if strength < 0.35 {
            pal.red
        } else if strength < 0.65 {
            pal.amber
        } else {
            pal.green
        };

        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(
                card(pal)
                    .w(px(500.0))
                    .p(px(20.0))
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(
                        div()
                            .text_color(pal.accent)
                            .font_weight(FontWeight::BOLD)
                            .text_lg()
                            .child("Create Encrypted Vault"),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(pal.subtle)
                            .child("Accounts and passwords are encrypted with AES-256-GCM using a key derived from your master password (PBKDF2-HMAC-SHA256, 600,000 iterations)."),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(pal.amber)
                            .child("There is no password recovery. If you forget your master password, the vault cannot be decrypted."),
                    )
                    .child(div().h(px(1.0)).w_full().bg(pal.border))
                    .child(field("Master Password", &self.master_input, pal))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(3.0))
                            .child(
                                div()
                                    .h(px(6.0))
                                    .w_full()
                                    .rounded_full()
                                    .bg(pal.panel)
                                    .child(
                                        div()
                                            .h_full()
                                            .rounded_full()
                                            .bg(bar_color)
                                            .w(gpui_kit::relative(strength.clamp(0.02, 1.0))),
                                    ),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(pal.muted)
                                    .child(format!("Strength: {strength_label}")),
                            ),
                    )
                    .child(field("Confirm Master Password", &self.master_confirm_input, pal))
                    .child(
                        btn("create-vault")
                            .primary()
                            .label("Create Vault")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.try_create_vault(window, cx);
                            })),
                    ),
            )
            .into_any_element()
    }

    fn render_unlock(&self, pal: ThemePalette, cx: &mut Context<Self>) -> AnyElement {
        let now = Instant::now();
        let cooling = self.cooldown_until.filter(|&t| now < t);
        let btn_label = match cooling {
            Some(t) => format!("Please wait {:.1}s...", (t - now).as_secs_f64()),
            None => "Unlock Vault".to_owned(),
        };
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(
                card(pal)
                    .w(px(440.0))
                    .p(px(20.0))
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(
                        div()
                            .text_color(pal.accent)
                            .font_weight(FontWeight::BOLD)
                            .text_lg()
                            .child("Vault Locked"),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(pal.subtle)
                            .child("Enter your master password to decrypt saved accounts."),
                    )
                    .child(div().h(px(1.0)).w_full().bg(pal.border))
                    .child(field("Master Password", &self.master_input, pal))
                    .child(
                        btn("unlock-vault")
                            .primary()
                            .disabled(cooling.is_some())
                            .label(btn_label)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.try_unlock(window, cx);
                            })),
                    ),
            )
            .into_any_element()
    }

    // ---------------------------------------------------------------- accounts table

    fn hotkey_control(
        &self,
        chip_id: ElementId,
        clear_id: ElementId,
        target: CaptureTarget,
        allow_clear: bool,
        pal: ThemePalette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let hk = self.hotkey_for(target);
        let capturing = self.capture == Some(target);
        let conflict = hk.is_set()
            && self
                .hk_status
                .get(&target_hotkey_id(target))
                .is_some_and(|ok| !*ok);
        let label = if capturing {
            "Press keys... (Esc)".to_owned()
        } else if hk.is_set() {
            win_bridge::format_hotkey(hk.mods, hk.vk)
        } else {
            "Bind".to_owned()
        };
        div()
            .flex()
            .items_center()
            .gap(px(4.0))
            .child(
                btn(chip_id)
                    .with_size(Size::Small)
                    .label(label)
                    .when(capturing, |b| b.primary())
                    .when(conflict, |b| b.danger())
                    .when(!hk.is_set() && !capturing, |b| b.outline())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.begin_capture(target);
                        cx.notify();
                    })),
            )
            .when(hk.is_set() && allow_clear && !capturing, |d| {
                d.child(
                    btn(clear_id)
                        .with_size(Size::Small)
                        .ghost()
                        .label("x")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.clear_hotkey(target);
                            cx.notify();
                        })),
                )
            })
            .when(conflict, |d| {
                d.child(div().text_xs().text_color(pal.red).child("in use"))
            })
    }

    fn sort_header(
        &self,
        id: &'static str,
        title: &'static str,
        col: SortColumn,
        pal: ThemePalette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let active = self.settings.sort_column == col;
        let arrow = if !active {
            ""
        } else if self.settings.sort_ascending {
            "  \u{25B2}"
        } else {
            "  \u{25BC}"
        };
        div()
            .id(id)
            .cursor_pointer()
            .text_color(if active { pal.accent } else { pal.subtle })
            .font_weight(FontWeight::SEMIBOLD)
            .hover(|s| s.text_color(pal.accent))
            .child(format!("{title}{arrow}"))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.toggle_sort(col);
                cx.notify();
            }))
    }

    fn render_accounts_card(&self, pal: ThemePalette, cx: &mut Context<Self>) -> AnyElement {
        let count = self.vault.accounts().len();
        let active_idx = self.vault.active_index();
        let order = self.display_order();
        let login_hk = self.login_hotkey();

        let mut rows: Vec<AnyElement> = Vec::with_capacity(count);
        for (row_pos, &i) in order.iter().enumerate() {
            let acc = &self.vault.accounts()[i];
            let is_active = i as i32 == active_idx;
            let confirming = self.confirm_delete_index == Some(i);
            let server_col = server_color(&acc.server, pal);
            let can_send = !self.typer.is_busy()
                && self.monitor.clients().iter().any(|c| {
                    c.server == acc.server && c.state == ClientState::AtLogin && c.hwnd_raw != 0
                });
            let striped = row_pos % 2 == 1;
            let label = if acc.label.is_empty() {
                "-".to_owned()
            } else {
                acc.label.clone()
            };

            let select_area = div()
                .id(("acct-sel", i))
                .flex_1()
                .min_w(px(0.0))
                .h_full()
                .flex()
                .items_center()
                .gap(px(10.0))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.select_account(i);
                    cx.notify();
                }))
                .child(
                    // radio indicator
                    div()
                        .w(px(44.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            div()
                                .size(px(16.0))
                                .rounded_full()
                                .border_2()
                                .border_color(if is_active { pal.accent } else { pal.input_border })
                                .flex()
                                .items_center()
                                .justify_center()
                                .when(is_active, |d| {
                                    d.child(div().size(px(8.0)).rounded_full().bg(pal.accent))
                                }),
                        ),
                )
                .child(
                    div()
                        .w(px(58.0))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(badge(acc.server.id().to_owned(), server_col)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .when(is_active, |d| d.font_weight(FontWeight::SEMIBOLD))
                        .text_color(if acc.label.is_empty() { pal.muted } else { pal.text })
                        .child(label),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .text_color(pal.text)
                        .child(acc.username.clone()),
                );

            let actions = if confirming {
                div()
                    .w(px(230.0))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap(px(6.0))
                    .child(div().text_color(pal.red).child("Delete?"))
                    .child(
                        btn(("acct-del-yes", i))
                            .with_size(Size::Small)
                            .danger()
                            .label("Yes")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.delete_account(i);
                                cx.notify();
                            })),
                    )
                    .child(
                        btn(("acct-del-no", i))
                            .with_size(Size::Small)
                            .label("No")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.confirm_delete_index = None;
                                cx.notify();
                            })),
                    )
            } else {
                let send_icon = if self.settings.dark_theme {
                    self.icon_send.clone()
                } else {
                    self.icon_send_dark.clone()
                };
                div()
                    .w(px(230.0))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap(px(6.0))
                    .child(
                        btn(("acct-send", i))
                            .with_size(Size::Small)
                            .success()
                            .child(img(send_icon).size(px(13.0)).object_fit(ObjectFit::Contain))
                            .label("Send")
                            .disabled(!can_send)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.select_account(i);
                                this.touch_activity();
                                this.run_login_for(i, false);
                                cx.notify();
                            })),
                    )
                    .child(
                        btn(("acct-edit", i))
                            .with_size(Size::Small)
                            .child(img(self.icon_edit.clone()).size(px(13.0)).object_fit(ObjectFit::Contain))
                            .label("Edit")
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.open_edit_account_form(i, window, cx);
                            })),
                    )
                    .child(
                        btn(("acct-del", i))
                            .with_size(Size::Small)
                            .danger()
                            .ghost()
                            .child(img(self.icon_delete.clone()).size(px(13.0)).object_fit(ObjectFit::Contain))
                            .label("Delete")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.confirm_delete_index = Some(i);
                                cx.notify();
                            })),
                    )
            };

            rows.push(
                div()
                    .id(("acct-row", i))
                    .w_full()
                    .h(px(32.0))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .px(px(6.0))
                    .border_b_1()
                    .border_color(with_alpha(pal.border, 0.6))
                    .bg(if is_active {
                        with_alpha(pal.primary, if pal.dark { 0.14 } else { 0.10 })
                    } else if striped {
                        with_alpha(pal.panel, 0.45)
                    } else {
                        with_alpha(pal.panel, 0.0)
                    })
                    .hover(|s| s.bg(with_alpha(pal.panel_hover, 0.6)))
                    .child(select_area)
                    .child(
                        div().w(px(170.0)).flex_shrink_0().child(self.hotkey_control(
                            ("acct-hk", i).into(),
                            ("acct-hk-clr", i).into(),
                            CaptureTarget::Account(i),
                            true,
                            pal,
                            cx,
                        )),
                    )
                    .child(actions)
                    .into_any_element(),
            );
        }

        let header_row = div()
            .w_full()
            .h(px(32.0))
            .flex_shrink_0()
            .flex()
            .items_center()
            .gap(px(10.0))
            .px(px(6.0))
            .bg(pal.panel)
            .rounded(px(5.0))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        div()
                            .w(px(44.0))
                            .text_center()
                            .text_color(pal.subtle)
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Active"),
                    )
                    .child(
                        div()
                            .id("sort-server")
                            .w(px(58.0))
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .text_color(pal.accent)
                            .font_weight(FontWeight::SEMIBOLD)
                            .hover(|s| s.text_color(pal.text))
                            .child(if self.settings.server_hr_first {
                                "Server \u{25B2}"
                            } else {
                                "Server \u{25BC}"
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.settings.server_hr_first = !this.settings.server_hr_first;
                                this.save_settings();
                                cx.notify();
                            })),
                    )
                    .child(div().flex_1().child(self.sort_header("sort-label", "Label", SortColumn::Label, pal, cx)))
                    .child(div().flex_1().child(self.sort_header("sort-user", "Username", SortColumn::Username, pal, cx))),
            )
            .child(
                div()
                    .w(px(170.0))
                    .flex_shrink_0()
                    .text_color(pal.subtle)
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Hotkey"),
            )
            .child(
                div()
                    .w(px(230.0))
                    .flex_shrink_0()
                    .text_right()
                    .pr(px(8.0))
                    .text_color(pal.subtle)
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Actions"),
            );

        card(pal)
            .flex_1()
            .min_h(px(120.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_baseline()
                            .gap(px(8.0))
                            .child(section_title(&format!("Saved Accounts ({count})"), pal))
                            .child(
                                div().text_sm().text_color(pal.muted).child(format!(
                                    "active account fires on {}",
                                    win_bridge::format_hotkey(login_hk.mods, login_hk.vk)
                                )),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(
                                btn("acct-hide-toggle")
                                    .with_size(Size::Small)
                                    .outline()
                                    .tooltip(if self.hide_accounts {
                                        "Show saved accounts"
                                    } else {
                                        "Hide saved accounts"
                                    })
                                    .child(
                                        img(if self.hide_accounts {
                                            self.icon_eye_off.clone()
                                        } else {
                                            self.icon_eye.clone()
                                        })
                                        .size(px(14.0))
                                        .object_fit(ObjectFit::Contain),
                                    )
                                    .label(if self.hide_accounts { "Show" } else { "Hide" })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.hide_accounts = !this.hide_accounts;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                btn("acct-add")
                                    .primary()
                                    .with_size(Size::Small)
                                    .child(img(self.icon_add.clone()).size(px(14.0)).object_fit(ObjectFit::Contain))
                                    .label("Add Account")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.open_add_account_form(window, cx);
                                    })),
                            ),
                    ),
            )
            .child(if self.hide_accounts {
                div()
                    .flex_1()
                    .min_h(px(0.0))
                    .rounded(px(6.0))
                    .bg(if pal.dark {
                        Hsla::from(rgb(0x000000))
                    } else {
                        pal.surface_alt
                    })
                    .border_1()
                    .border_color(pal.border)
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_sm()
                            .text_color(pal.subtle)
                            .child("Saved accounts hidden"),
                    )
                    .child(
                        btn("acct-unhide")
                            .with_size(Size::Small)
                            .label("Show Accounts")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.hide_accounts = false;
                                cx.notify();
                            })),
                    )
                    .into_any_element()
            } else if count == 0 {
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(pal.muted)
                    .child("No accounts saved yet. Click \"+ Add Account\" to add your first login.")
                    .into_any_element()
            } else {
                div()
                    .flex_1()
                    .min_h(px(0.0))
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(header_row)
                    .child(
                        div()
                            .id("acct-scroll")
                            .flex_1()
                            .min_h(px(0.0))
                            .overflow_y_scroll()
                            .flex()
                            .flex_col()
                            .children(rows),
                    )
                    .into_any_element()
            })
            .into_any_element()
    }

    fn render_clients_card(&self, pal: ThemePalette, cx: &mut Context<Self>) -> AnyElement {
        let clients = self.monitor.clients();
        let fg_hwnd = win_bridge::get_foreground_hwnd_raw();
        let mut rows: Vec<AnyElement> = Vec::new();
        for cl in clients {
            let focused = cl.hwnd_raw != 0 && cl.hwnd_raw == fg_hwnd;
            let (dot, status) = self.client_dot(cl, pal);
            rows.push(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .py(px(3.0))
                    .child(div().size(px(9.0)).rounded_full().bg(dot))
                    .child(badge(cl.server.id().to_owned(), server_color(&cl.server, pal)))
                    .child(div().font_weight(FontWeight::SEMIBOLD).child(format!("PID {}", cl.pid)))
                    .when(focused, |d| d.child(badge("Focused", pal.accent)))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_color(dot)
                            .child(status),
                    )
                    .into_any_element(),
            );
        }

        card(pal)
            .flex_1()
            .min_w(px(0.0))
            .h(px(156.0))
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(section_title(&format!("Running Clients ({})", clients.len()), pal))
                    .child(
                        btn("clients-refresh")
                            .with_size(Size::Small)
                            .ghost()
                            .label("Refresh")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.monitor.refresh();
                                this.last_client_refresh = Instant::now();
                                cx.notify();
                            })),
                    ),
            )
            .child(if rows.is_empty() {
                div()
                    .text_color(pal.muted)
                    .child("No OSRO client processes detected.")
                    .into_any_element()
            } else {
                div()
                    .id("clients-scroll")
                    .flex_1()
                    .min_h(px(0.0))
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .children(rows)
                    .into_any_element()
            })
            .into_any_element()
    }

    fn render_settings_card(&self, pal: ThemePalette, cx: &mut Context<Self>) -> AnyElement {
        let auto_lock = self.settings.auto_lock_minutes > 0;
        let auto_hide = self.settings.auto_hide_seconds > 0;
        card(pal)
            .w(px(360.0))
            .flex_shrink_0()
            .h(px(156.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(section_title("Settings", pal))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        div().cursor_pointer().child(
                            Checkbox::new("set-autolock")
                                .label("Auto-lock vault")
                                .checked(auto_lock)
                                .on_click(cx.listener(|this, checked: &bool, window, cx| {
                                    this.settings.auto_lock_minutes = if *checked { 15 } else { 0 };
                                    this.save_settings();
                                    this.sync_sliders_from_settings(window, cx);
                                    cx.notify();
                                })),
                        ),
                    )
                    .when(auto_lock, |d| {
                        d.child(
                            div()
                                .w(px(100.0))
                                .cursor_pointer()
                                .child(Slider::new(&self.sl_autolock)),
                        )
                        .child(
                            div()
                                .text_sm()
                                .text_color(pal.subtle)
                                .child(format!("{} min", self.settings.auto_lock_minutes)),
                        )
                    }),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        div().cursor_pointer().child(
                            Checkbox::new("set-autohide")
                                .label("Auto-hide accounts")
                                .checked(auto_hide)
                                .on_click(cx.listener(|this, checked: &bool, window, cx| {
                                    this.settings.auto_hide_seconds = if *checked { 30 } else { 0 };
                                    this.save_settings();
                                    this.sync_sliders_from_settings(window, cx);
                                    cx.notify();
                                })),
                        ),
                    )
                    .when(auto_hide, |d| {
                        d.child(
                            div()
                                .w(px(95.0))
                                .cursor_pointer()
                                .child(Slider::new(&self.sl_autohide)),
                        )
                        .child(
                            div()
                                .text_sm()
                                .text_color(pal.subtle)
                                .child(format!("{} s", self.settings.auto_hide_seconds)),
                        )
                    }),
            )
            .child(
                div().cursor_pointer().child(
                    Checkbox::new("set-hide-capture")
                        .label("Hide from screen capture")
                        .checked(self.settings.hide_from_capture)
                        .on_click(cx.listener(|this, checked: &bool, _, cx| {
                            this.settings.hide_from_capture = *checked;
                            this.apply_settings_to_system();
                            this.save_settings();
                            cx.notify();
                        })),
                ),
            )
            .into_any_element()
    }

    fn render_main(&self, pal: ThemePalette, cx: &mut Context<Self>) -> AnyElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .p(px(12.0))
            .child(self.render_accounts_card(pal, cx))
            .child(
                div()
                    .w_full()
                    .flex_shrink_0()
                    .flex()
                    .gap(px(10.0))
                    .child(self.render_clients_card(pal, cx))
                    .child(self.render_settings_card(pal, cx)),
            )
            .into_any_element()
    }

    // ---------------------------------------------------------------- modals

    #[allow(clippy::too_many_arguments)]
    fn modal_shell(
        &self,
        pal: ThemePalette,
        width: f32,
        icon: Option<&Arc<Image>>,
        title: &str,
        subtitle: Option<&str>,
        body: AnyElement,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        div()
            .id("modal-backdrop")
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .bg(with_alpha(pal.base, 0.80))
            .flex()
            .items_center()
            .justify_center()
            .occlude()
            .on_click(cx.listener(|this, _, window, cx| {
                this.close_modal(window, cx);
            }))
            .child(
                div()
                    .id("modal-card")
                    .w(px(width))
                    .max_h(gpui_kit::relative(0.92))
                    .overflow_hidden()
                    .bg(pal.surface)
                    .border_1()
                    .border_color(pal.input_border)
                    .rounded(px(10.0))
                    .flex()
                    .flex_col()
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .on_mouse_down(gpui_kit::MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(
                        div()
                            .w_full()
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .justify_between()
                            .px(px(16.0))
                            .py(px(10.0))
                            .bg(header_gradient(pal))
                            .border_b_1()
                            .border_color(pal.border)
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(10.0))
                                    .when_some(icon.cloned(), |d, ic| {
                                        d.child(img(ic).size(px(18.0)).object_fit(ObjectFit::Contain))
                                    })
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .child(
                                                div()
                                                    .text_color(pal.text)
                                                    .font_weight(FontWeight::BOLD)
                                                    .child(title.to_owned()),
                                            )
                                            .when_some(subtitle.map(str::to_owned), |d, s| {
                                                d.child(div().text_xs().text_color(pal.subtle).child(s))
                                            }),
                                    ),
                            )
                            .child(
                                btn("modal-close")
                                    .with_size(Size::Small)
                                    .ghost()
                                    .label("x")
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.close_modal(window, cx);
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .id("modal-body-scroll")
                            .flex_1()
                            .min_h(px(0.0))
                            .overflow_y_scroll()
                            .p(px(16.0))
                            .child(body),
                    ),
            )
            .into_any_element()
    }

    fn render_account_modal(&self, pal: ThemePalette, cx: &mut Context<Self>) -> AnyElement {
        let is_new = self.editing_index.is_none();
        let mut servers: Vec<ServerType> = ServerType::KNOWN.to_vec();
        if let ServerType::Other(_) = self.acct_server {
            servers.push(self.acct_server.clone());
        }
        let mut server_row = div().flex().items_center().gap(px(6.0));
        for (n, s) in servers.into_iter().enumerate() {
            let selected = s == self.acct_server;
            let s_for_click = s.clone();
            server_row = server_row.child(
                btn(("acct-srv", n))
                    .with_size(Size::Small)
                    .label(s.label())
                    .when(selected, |b| b.primary())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.acct_server = s_for_click.clone();
                        cx.notify();
                    })),
            );
        }
        let unmapped = self
            .acct_server
            .profile()
            .map(|p| !p.mapped)
            .unwrap_or(true);

        let body = div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(field("Label (optional)", &self.acct_label_input, pal))
            .child(field("Username / ID", &self.acct_user_input, pal))
            .child(field("Password", &self.acct_pw_input, pal))
            .child(
                div().cursor_pointer().child(
                    Checkbox::new("acct-show-pw")
                        .label("Show password")
                        .checked(self.show_acc_pw)
                        .on_click(cx.listener(|this, checked: &bool, window, cx| {
                            this.show_acc_pw = *checked;
                            let masked = !*checked;
                            let pw = this.acct_pw_input.clone();
                            pw.update(cx, |s, cx| s.set_masked(masked, window, cx));
                            cx.notify();
                        })),
                ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(div().text_sm().text_color(pal.subtle).child("Server"))
                    .child(server_row)
                    .when(unmapped, |d| {
                        d.child(div().text_xs().text_color(pal.amber).child(
                            "Memory for this server isn't mapped yet - login typing is disabled for it until support lands.",
                        ))
                    }),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(
                        btn("acct-cancel")
                            .child(img(self.icon_close.clone()).size(px(13.0)).object_fit(ObjectFit::Contain))
                            .label("Cancel")
                            .on_click(cx.listener(|this, _, window, cx| this.close_modal(window, cx))),
                    )
                    .child(
                        btn("acct-save")
                            .primary()
                            .child(img(self.icon_check.clone()).size(px(14.0)).object_fit(ObjectFit::Contain))
                            .label(if is_new { "Add Account" } else { "Save Changes" })
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.submit_account_form(window, cx);
                            })),
                    ),
            )
            .into_any_element();

        self.modal_shell(
            pal,
            440.0,
            Some(if is_new { &self.icon_add } else { &self.icon_edit }),
            if is_new { "Add New Account" } else { "Edit Account" },
            Some(if is_new {
                "Credentials are AES-256-GCM encrypted in your vault."
            } else {
                "Update your stored credentials."
            }),
            body,
            cx,
        )
    }

    fn render_hotkeys_modal(&self, pal: ThemePalette, cx: &mut Context<Self>) -> AnyElement {
        let row = |title: &str, desc: &str, control: AnyElement| {
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .py(px(6.0))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(div().font_weight(FontWeight::SEMIBOLD).child(title.to_owned()))
                        .child(div().text_xs().text_color(pal.muted).child(desc.to_owned())),
                )
                .child(control)
        };

        let login = self
            .hotkey_control(
                "hk-login".into(),
                "hk-login-clr".into(),
                CaptureTarget::Login,
                true,
                pal,
                cx,
            )
            .into_any_element();
        let next = self
            .hotkey_control(
                "hk-next".into(),
                "hk-next-clr".into(),
                CaptureTarget::NextAccount,
                true,
                pal,
                cx,
            )
            .into_any_element();
        let prev = self
            .hotkey_control(
                "hk-prev".into(),
                "hk-prev-clr".into(),
                CaptureTarget::PrevAccount,
                true,
                pal,
                cx,
            )
            .into_any_element();

        let body = div()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(row(
                "Login active account",
                "Types the active account into the focused login-screen client.",
                login,
            ))
            .child(div().h(px(1.0)).w_full().bg(pal.border))
            .child(row(
                "Next account",
                "Selects the next account in the table (wraps to the first).",
                next,
            ))
            .child(div().h(px(1.0)).w_full().bg(pal.border))
            .child(row(
                "Previous account",
                "Selects the previous account in the table (wraps to the last).",
                prev,
            ))
            .child(div().h(px(1.0)).w_full().bg(pal.border))
            .child(
                div()
                    .pt(px(8.0))
                    .text_sm()
                    .text_color(pal.subtle)
                    .child("Each account can also have its own hotkey - click the Hotkey cell on its row. Pressing it fires that account directly. Click a binding, then press the key combination (Esc cancels)."),
            )
            .child(
                div().flex().justify_end().pt(px(10.0)).child(
                    btn("hk-done")
                        .primary()
                        .child(img(self.icon_check.clone()).size(px(14.0)).object_fit(ObjectFit::Contain))
                        .label("Done")
                        .on_click(cx.listener(|this, _, window, cx| this.close_modal(window, cx))),
                ),
            )
            .into_any_element();
        self.modal_shell(
            pal,
            520.0,
            Some(&self.icon_keyboard),
            "Hotkeys",
            Some("Global hotkeys (work while another window is focused)"),
            body,
            cx,
        )
    }

    fn timing_row(
        &self,
        label: &str,
        tip: &str,
        slider: &Entity<SliderState>,
        value: i32,
        pal: ThemePalette,
    ) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap(px(12.0))
            .child(
                div()
                    .w(px(150.0))
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .child(div().child(label.to_owned()))
                    .child(div().text_xs().text_color(pal.muted).child(tip.to_owned())),
            )
            .child(div().flex_1().cursor_pointer().child(Slider::new(slider)))
            .child(
                div()
                    .w(px(58.0))
                    .text_right()
                    .text_color(pal.accent)
                    .child(format!("{value} ms")),
            )
    }

    fn render_settings_modal(&self, pal: ThemePalette, cx: &mut Context<Self>) -> AnyElement {
        let method = self.settings.input_method;
        let seq = self.settings.sequence;
        let hint = match method {
            InputMethod::PostMessage => "Sends keystrokes directly to the client window (works unfocused).",
            InputMethod::SendInput => "Synthesizes hardware scancodes while the client stays focused.",
        };

        let seg = |id: &'static str, label: &'static str, selected: bool| {
            btn(id)
                .with_size(Size::Small)
                .label(label)
                .when(selected, |b| b.primary())
        };

        let tab_bar = div().cursor_pointer().child(
            TabBar::new("settings-tabs")
                .segmented()
                .with_size(Size::Small)
                .selected_index(match self.settings_tab {
                    SettingsTab::Input => 0,
                    SettingsTab::Timing => 1,
                    SettingsTab::Password => 2,
                    SettingsTab::Info => 3,
                })
                .on_click(cx.listener(|this, idx: &usize, window, cx| {
                    this.settings_tab = match *idx {
                        1 => SettingsTab::Timing,
                        2 => {
                            let c = this.cm_cur_input.clone();
                            c.update(cx, |s, cx| s.focus(window, cx));
                            SettingsTab::Password
                        }
                        3 => SettingsTab::Info,
                        _ => SettingsTab::Input,
                    };
                    cx.notify();
                }))
                .children([
                    Tab::new()
                        .prefix(img(self.icon_keyboard.clone()).size(px(14.0)).flex_shrink_0().object_fit(ObjectFit::Contain))
                        .label("Input & Sequence"),
                    Tab::new()
                        .prefix(img(self.icon_clock.clone()).size(px(14.0)).flex_shrink_0().object_fit(ObjectFit::Contain))
                        .label("Timing & Delays"),
                    Tab::new()
                        .prefix(img(self.icon_key.clone()).size(px(14.0)).flex_shrink_0().object_fit(ObjectFit::Contain))
                        .label("Change Password"),
                    Tab::new()
                        .prefix(img(self.icon_info.clone()).size(px(14.0)).flex_shrink_0().object_fit(ObjectFit::Contain))
                        .label("Info"),
                ]),
        );

        let tab_content: AnyElement = match self.settings_tab {
            SettingsTab::Input => {
                let input_card = card(pal)
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(
                        div()
                            .flex()
                            .items_start()
                            .gap(px(12.0))
                            .child(div().w(px(110.0)).child("Input Method"))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.0))
                                    .child(
                                        div()
                                            .flex()
                                            .gap(px(6.0))
                                            .child(
                                                seg("adv-pm", "PostMessage", method == InputMethod::PostMessage)
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.settings.input_method = InputMethod::PostMessage;
                                                        this.save_settings();
                                                        cx.notify();
                                                    })),
                                            )
                                            .child(
                                                seg("adv-si", "SendInput", method == InputMethod::SendInput)
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.settings.input_method = InputMethod::SendInput;
                                                        this.save_settings();
                                                        cx.notify();
                                                    })),
                                            ),
                                    )
                                    .child(div().text_xs().text_color(pal.muted).child(hint)),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(12.0))
                            .child(div().w(px(110.0)).child("Sequence"))
                            .child(
                                div()
                                    .flex()
                                    .gap(px(6.0))
                                    .child(
                                        seg("adv-idpw", "ID + Password", seq == LoginSequence::IdTabPassword)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.settings.sequence = LoginSequence::IdTabPassword;
                                                this.save_settings();
                                                cx.notify();
                                            })),
                                    )
                                    .child(
                                        seg("adv-pwonly", "Password only", seq == LoginSequence::PasswordOnly)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.settings.sequence = LoginSequence::PasswordOnly;
                                                this.save_settings();
                                                cx.notify();
                                            })),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_start()
                            .gap(px(12.0))
                            .child(div().w(px(110.0)).child("Options"))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(6.0))
                                    .when(seq == LoginSequence::IdTabPassword, |d| {
                                        d.child(
                                            div().cursor_pointer().child(
                                                Checkbox::new("adv-clear-id")
                                                    .label("Clear ID field first")
                                                    .checked(self.settings.clear_id_field)
                                                    .on_click(cx.listener(|this, c: &bool, _, cx| {
                                                        this.settings.clear_id_field = *c;
                                                        this.save_settings();
                                                        cx.notify();
                                                    })),
                                            ),
                                        )
                                    })
                                    .child(
                                        div().cursor_pointer().child(
                                            Checkbox::new("adv-enter-twice")
                                                .label("Press Enter twice (confirm Service Select)")
                                                .checked(self.settings.press_enter)
                                                .on_click(cx.listener(|this, c: &bool, _, cx| {
                                                    this.settings.press_enter = *c;
                                                    this.save_settings();
                                                    cx.notify();
                                                })),
                                        ),
                                    ),
                            ),
                    );

                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(input_card)
                    .child(
                        div()
                            .px(px(10.0))
                            .py(px(6.0))
                            .rounded(px(5.0))
                            .border_1()
                            .border_color(with_alpha(pal.green, 0.45))
                            .bg(with_alpha(pal.green, 0.10))
                            .text_xs()
                            .text_color(pal.green)
                            .child("Login screen protection: enforced (in-game typing is strictly blocked)"),
                    )
                    .into_any_element()
            }
            SettingsTab::Timing => {
                let s = &self.settings;
                card(pal)
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(self.timing_row("Character Typing", "Delay between typed characters", &self.sl_key, s.key_delay_ms, pal))
                    .child(self.timing_row("Double-Enter Pause", "Between 1st and 2nd Return", &self.sl_enter, s.enter_delay_ms, pal))
                    .child(self.timing_row("Tab Switch Delay", "After Tab / focus alignment", &self.sl_tab, s.tab_delay_ms, pal))
                    .child(self.timing_row("Clear Backspace", "Between ID-field backspaces", &self.sl_clear, s.clear_delay_ms, pal))
                    .child(self.timing_row("Hardware Key Hold", "Key-down hold before key-up", &self.sl_hold, s.key_hold_ms, pal))
                    .into_any_element()
            }
            SettingsTab::Password => card(pal)
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(field("Current Master Password", &self.cm_cur_input, pal))
                .child(field("New Master Password", &self.cm_new_input, pal))
                .child(field("Confirm New Master Password", &self.cm_confirm_input, pal))
                .child(
                    div().flex().justify_end().pt(px(4.0)).child(
                        btn("cm-save")
                            .primary()
                            .child(img(self.icon_check.clone()).size(px(14.0)).object_fit(ObjectFit::Contain))
                            .label("Update Password")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.try_change_master(window, cx);
                            })),
                    ),
                )
                .into_any_element(),
            SettingsTab::Info => {
                let portable = storage::is_portable_mode();
                let mode_text = if cfg!(feature = "portable") {
                    "Portable (compiled-in portable feature)"
                } else if portable {
                    "Portable (portable.flag beside executable)"
                } else {
                    "Standard (User AppData)"
                };
                let storage_dir = self
                    .settings_path
                    .parent()
                    .map(|p| p.to_path_buf())
                    .unwrap_or_else(storage::get_storage_dir);
                let vault_path = storage_dir.join("ORLogin.vault");
                let vault_bak_path = storage_dir.join("ORLogin.vault.bak");
                let flag_path = storage::get_exe_dir().join("portable.flag");
                let exe_path = std::env::current_exe().ok();

                let info_row = |label: &str, value: String, status: Option<(&str, Hsla)>| {
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(pal.subtle)
                                        .child(label.to_owned()),
                                )
                                .when_some(status, |d, (st, col)| d.child(badge(st, col))),
                        )
                        .child(
                            div()
                                .text_xs()
                                .font_family("Consolas")
                                .text_color(pal.text)
                                .child(value),
                        )
                };

                let exists_badge = |p: &std::path::Path| -> (&'static str, Hsla) {
                    if p.exists() {
                        ("Active", pal.green)
                    } else {
                        ("Not created", pal.muted)
                    }
                };

                card(pal)
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(info_row(
                        "Storage Mode",
                        mode_text.to_owned(),
                        Some(if portable {
                            ("Portable", pal.amber)
                        } else {
                            ("UserData", pal.accent)
                        }),
                    ))
                    .child(info_row(
                        "Settings File",
                        self.settings_path.display().to_string(),
                        Some(exists_badge(&self.settings_path)),
                    ))
                    .child(info_row(
                        "Vault File",
                        vault_path.display().to_string(),
                        Some(exists_badge(&vault_path)),
                    ))
                    .child(info_row(
                        "Vault Backup",
                        vault_bak_path.display().to_string(),
                        Some(exists_badge(&vault_bak_path)),
                    ))
                    .child(info_row(
                        "Portable Flag",
                        flag_path.display().to_string(),
                        Some(if flag_path.exists() {
                            ("Present", pal.green)
                        } else {
                            ("Absent", pal.muted)
                        }),
                    ))
                    .when_some(exe_path, |d, p| {
                        d.child(info_row("Executable", p.display().to_string(), None))
                    })
                    .into_any_element()
            }
        };

        let body = div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(tab_bar)
            .child(tab_content)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .pt(px(4.0))
                    .child(
                        btn("adv-reset")
                            .child(img(self.icon_reset.clone()).size(px(13.0)).object_fit(ObjectFit::Contain))
                            .label("Reset to Defaults")
                            .on_click(cx.listener(|this, _, window, cx| {
                                let d = VaultSettings::default();
                                this.settings.key_delay_ms = d.key_delay_ms;
                                this.settings.enter_delay_ms = d.enter_delay_ms;
                                this.settings.tab_delay_ms = d.tab_delay_ms;
                                this.settings.clear_delay_ms = d.clear_delay_ms;
                                this.settings.key_hold_ms = d.key_hold_ms;
                                this.settings.input_method = d.input_method;
                                this.settings.sequence = d.sequence;
                                this.settings.clear_id_field = d.clear_id_field;
                                this.settings.press_enter = d.press_enter;
                                this.settings.require_login_screen = d.require_login_screen;
                                this.settings.window_bounds = None;
                                this.layout_dirty_at = None;
                                reset_window_bounds_to_default(this.hwnd_raw, window, cx);
                                this.save_settings();
                                this.sync_sliders_from_settings(window, cx);
                                let c = this.pal().green;
                                this.flash_status("Settings reset to defaults", c);
                                cx.notify();
                            })),
                    )
                    .child(
                        btn("adv-done")
                            .primary()
                            .child(img(self.icon_check.clone()).size(px(14.0)).object_fit(ObjectFit::Contain))
                            .label("Done")
                            .on_click(cx.listener(|this, _, window, cx| this.close_modal(window, cx))),
                    ),
            )
            .into_any_element();
        self.modal_shell(
            pal,
            540.0,
            Some(&self.icon_gear),
            "Settings",
            Some("Changes are saved automatically"),
            body,
            cx,
        )
    }

    fn render_about_modal(&self, pal: ThemePalette, cx: &mut Context<Self>) -> AnyElement {
        let body = div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .child(img(self.logo.clone()).size(px(44.0)).object_fit(ObjectFit::Contain))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .text_color(pal.accent)
                                    .font_weight(FontWeight::BOLD)
                                    .text_lg()
                                    .child(format!("OSRO Login Helper {VERSION_LABEL}")),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(pal.subtle)
                                    .child("Highrate & Midrate account vault and login helper"),
                            ),
                    ),
            )
            .child(
                div().text_sm().text_color(pal.muted).child(
                    "Stores your accounts encrypted on your PC, logs in with one click or a global hotkey, and automatically blocks typing while you are in-game so credentials never leak into chat.",
                ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(div().font_weight(FontWeight::SEMIBOLD).child("Project page:"))
                    .child(Link::new("about-link").href(GITHUB_URL).child(GITHUB_URL)),
            )
            .child(
                div().flex().justify_end().child(
                    btn("about-close")
                        .primary()
                        .child(img(self.icon_check.clone()).size(px(14.0)).object_fit(ObjectFit::Contain))
                        .label("Close")
                        .on_click(cx.listener(|this, _, window, cx| this.close_modal(window, cx))),
                ),
            )
            .into_any_element();
        self.modal_shell(pal, 460.0, Some(&self.logo), "About ORLogin", None, body, cx)
    }
}

impl gpui_kit::Render for ORLoginApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pal = self.pal();
        let unlocked = self.vault.is_unlocked();

        let body: AnyElement = if !self.vault.exists() {
            self.render_create_vault(pal, cx)
        } else if !unlocked {
            self.render_unlock(pal, cx)
        } else {
            self.render_main(pal, cx)
        };

        let modal: Option<AnyElement> = if unlocked {
            match self.modal {
                Modal::None => None,
                Modal::Account => Some(self.render_account_modal(pal, cx)),
                Modal::Settings => Some(self.render_settings_modal(pal, cx)),
                Modal::Hotkeys => Some(self.render_hotkeys_modal(pal, cx)),
                Modal::About => Some(self.render_about_modal(pal, cx)),
            }
        } else if self.modal == Modal::About {
            Some(self.render_about_modal(pal, cx))
        } else {
            None
        };

        let titlebar = TitleBar::new()
            .bg(pal.surface_alt)
            .border_b_1()
            .border_color(pal.border)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(img(self.logo_sm.clone()).size(px(16.0)).object_fit(ObjectFit::Contain))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(pal.text)
                            .child(format!("OSRO Login Helper {VERSION_LABEL}")),
                    ),
            );

        div()
            .id("orlogin-root")
            .track_focus(&self.focus_handle)
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(pal.base)
            .text_color(pal.text)
            .border_1()
            .border_color(pal.border)
            .on_mouse_move(cx.listener(|this, _, _, _| this.touch_activity()))
            .on_mouse_down(
                gpui_kit::MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.touch_activity();
                    if this.vault.is_unlocked() && this.modal == Modal::None {
                        this.focus_handle.focus(window, cx);
                    }
                }),
            )
            .capture_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                this.touch_activity();
                match ev.keystroke.key.as_str() {
                    "escape" => this.on_escape(window, cx),
                    "up" | "down"
                        if this.vault.is_unlocked()
                            && this.modal == Modal::None
                            && this.capture.is_none()
                            && !this.hide_accounts =>
                    {
                        let step = if ev.keystroke.key == "up" { -1 } else { 1 };
                        this.step_active(step);
                        cx.notify();
                    }
                    _ => {}
                }
            }))
            .child(titlebar)
            .child(self.render_header(pal, cx))
            .child(div().flex_1().min_h(px(0.0)).child(body))
            .child(self.render_status_bar(pal))
            .children(modal)
    }
}

fn estimate_strength(pw: &str) -> (f32, &'static str) {
    let mut lower = false;
    let mut upper = false;
    let mut digit = false;
    let mut symbol = false;
    for b in pw.bytes() {
        if b.is_ascii_lowercase() {
            lower = true;
        } else if b.is_ascii_uppercase() {
            upper = true;
        } else if b.is_ascii_digit() {
            digit = true;
        } else {
            symbol = true;
        }
    }
    let classes = lower as u8 + upper as u8 + digit as u8 + symbol as u8;
    let mut score = (pw.len() as f32 / 16.0).min(1.0) * 0.65 + (classes as f32 / 4.0) * 0.35;
    if pw.len() < 8 {
        score = score.min(0.25);
        (score, "Weak (under 8 chars)")
    } else if score < 0.55 {
        (score, "Fair")
    } else if score < 0.80 {
        (score, "Good")
    } else {
        (score, "Strong")
    }
}

fn cmp_nocase(a: &str, b: &str) -> std::cmp::Ordering {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    let mut ia = 0usize;
    let mut ib = 0usize;

    while ia < ab.len() && ib < bb.len() {
        let ca = ab[ia];
        let cb = bb[ib];

        if ca.is_ascii_digit() && cb.is_ascii_digit() {
            let start_a = ia;
            while ia < ab.len() && ab[ia].is_ascii_digit() {
                ia += 1;
            }
            let start_b = ib;
            while ib < bb.len() && bb[ib].is_ascii_digit() {
                ib += 1;
            }

            let mut trim_a = start_a;
            while trim_a < ia && ab[trim_a] == b'0' {
                trim_a += 1;
            }
            let mut trim_b = start_b;
            while trim_b < ib && bb[trim_b] == b'0' {
                trim_b += 1;
            }

            let sig_ord = (ia - trim_a)
                .cmp(&(ib - trim_b))
                .then_with(|| ab[trim_a..ia].cmp(&bb[trim_b..ib]));
            if sig_ord != std::cmp::Ordering::Equal {
                return sig_ord;
            }
            let raw_len_ord = (ia - start_a).cmp(&(ib - start_b));
            if raw_len_ord != std::cmp::Ordering::Equal {
                return raw_len_ord.reverse();
            }
        } else {
            let ord = ca.to_ascii_lowercase().cmp(&cb.to_ascii_lowercase());
            if ord != std::cmp::Ordering::Equal {
                return ord;
            }
            ia += 1;
            ib += 1;
        }
    }
    ab.len().cmp(&bb.len())
}

fn capture_window_bounds(window: &Window) -> SavedWindowBounds {
    let (b, maximized) = match window.window_bounds() {
        WindowBounds::Windowed(b) => (b, false),
        WindowBounds::Maximized(b) => (b, true),
        WindowBounds::Fullscreen(b) => (b, true),
    };
    SavedWindowBounds {
        x: b.origin.x.into(),
        y: b.origin.y.into(),
        width: b.size.width.into(),
        height: b.size.height.into(),
        maximized,
    }
}

fn reset_window_bounds_to_default(hwnd_raw: isize, window: &mut Window, cx: &App) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        SetWindowPos, ShowWindow, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER, SW_RESTORE,
    };

    if hwnd_raw != 0 {
        unsafe {
            let _ = ShowWindow(HWND(hwnd_raw as *mut _), SW_RESTORE);
        }
    }
    window.resize(size(px(DEFAULT_WINDOW_WIDTH), px(DEFAULT_WINDOW_HEIGHT)));

    if hwnd_raw != 0 {
        if let Some(disp) = window.display(cx) {
            let vis = disp.visible_bounds();
            let scale = window.scale_factor();
            let target_x = f32::from(vis.origin.x)
                + ((f32::from(vis.size.width) - DEFAULT_WINDOW_WIDTH) * 0.5).max(0.0);
            let target_y = f32::from(vis.origin.y)
                + ((f32::from(vis.size.height) - DEFAULT_WINDOW_HEIGHT) * 0.5).max(0.0);
            let phys_x = (target_x * scale).round() as i32;
            let phys_y = (target_y * scale).round() as i32;
            unsafe {
                let _ = SetWindowPos(
                    HWND(hwnd_raw as *mut _),
                    None,
                    phys_x,
                    phys_y,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::cmp_nocase;

    #[test]
    fn natural_sorting_orders_numbers_correctly() {
        let mut items = ["t10", "t2", "T1", "t9", "t11", "t3", "acc20", "acc3"];
        items.sort_by(|a, b| cmp_nocase(a, b));
        assert_eq!(items, ["acc3", "acc20", "T1", "t2", "t3", "t9", "t10", "t11"]);
    }
}
