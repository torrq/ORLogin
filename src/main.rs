#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use gpui_kit::component::TitleBar;
use gpui_kit::{
    point, px, size, App, AppContext as _, Bounds, DisplayId, WindowBounds, WindowOptions,
};
use orlogin::app::{ORLoginApp, VERSION_LABEL};
use orlogin::config::{
    self, SavedWindowBounds, DEFAULT_WINDOW_HEIGHT, DEFAULT_WINDOW_WIDTH,
};
use orlogin::security::secure;
use orlogin::storage;
use orlogin::win_bridge;
use std::ffi::c_void;
use windows::core::w;
use windows::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE};
use windows::Win32::System::LibraryLoader::{
    GetModuleHandleW, GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32,
};
use windows::Win32::System::Threading::CreateMutexW;

const BASE_SEARCH_PATH_ENABLE_SAFE_SEARCHMODE: u32 = 0x0000_0001;
const BASE_SEARCH_PATH_PERMANENT: u32 = 0x0000_8000;

struct MutexGuard(HANDLE);
impl Drop for MutexGuard {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }
}

/// Hardens DLL search order at process startup via dynamic `GetProcAddress` lookup
/// (preserving legacy Windows 7 compatibility without hard import failure).
fn apply_dll_search_hardening() {
    unsafe {
        let Ok(h_k32) = GetModuleHandleW(w!("kernel32.dll")) else {
            return;
        };
        if let Some(p_fn) = GetProcAddress(h_k32, windows::core::s!("SetDefaultDllDirectories")) {
            let f: unsafe extern "system" fn(u32) -> i32 = std::mem::transmute(p_fn);
            f(LOAD_LIBRARY_SEARCH_SYSTEM32.0);
        }
        if let Some(p_fn) = GetProcAddress(h_k32, windows::core::s!("SetSearchPathMode")) {
            let f: unsafe extern "system" fn(u32) -> i32 = std::mem::transmute(p_fn);
            f(BASE_SEARCH_PATH_ENABLE_SAFE_SEARCHMODE | BASE_SEARCH_PATH_PERMANENT);
        }
    }
}

fn acquire_single_instance_mutex() -> Option<MutexGuard> {
    unsafe {
        let Ok(h_mutex) = CreateMutexW(None, true, w!("Local\\ORLogin_SingleInstance_Mutex_B6D83D71"))
        else {
            return None;
        };
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let _ = CloseHandle(h_mutex);
            win_bridge::activate_existing_window_by_prefix("OSRO Login Helper");
            return None;
        }
        let _: *mut c_void = h_mutex.0;
        Some(MutexGuard(h_mutex))
    }
}

fn resolve_startup_bounds(
    saved: Option<SavedWindowBounds>,
    cx: &App,
) -> (WindowBounds, Option<DisplayId>) {
    let fallback = WindowBounds::centered(
        None,
        size(px(DEFAULT_WINDOW_WIDTH), px(DEFAULT_WINDOW_HEIGHT)),
        cx,
    );
    let Some(wb) = saved.filter(|b| b.is_valid()) else {
        return (fallback, None);
    };
    let rect = Bounds::new(
        point(px(wb.x), px(wb.y)),
        size(px(wb.width), px(wb.height)),
    );
    let displays = cx.displays();
    let matched_display = if !displays.is_empty() {
        let center = rect.center();
        displays
            .iter()
            .find(|d| d.bounds().contains(&center))
            .or_else(|| {
                displays.iter().find(|d| {
                    let vis = d.visible_bounds();
                    let r_right = rect.origin.x + rect.size.width;
                    let r_bottom = rect.origin.y + rect.size.height;
                    let v_right = vis.origin.x + vis.size.width;
                    let v_bottom = vis.origin.y + vis.size.height;
                    r_right > vis.origin.x + px(40.0)
                        && rect.origin.x < v_right - px(40.0)
                        && r_bottom > vis.origin.y + px(40.0)
                        && rect.origin.y < v_bottom - px(40.0)
                })
            })
            .map(|d| d.id())
    } else {
        None
    };
    if !displays.is_empty() && matched_display.is_none() {
        return (fallback, None);
    }
    let bounds = if wb.maximized {
        WindowBounds::Maximized(rect)
    } else {
        WindowBounds::Windowed(rect)
    };
    (bounds, matched_display)
}

fn main() {
    apply_dll_search_hardening();
    secure::init_process_memory();

    let Some(_instance_guard) = acquire_single_instance_mutex() else {
        return;
    };

    let storage_dir = storage::get_storage_dir();
    let settings_path = storage_dir.join("ORLogin.settings.json");
    let settings = config::load_settings(&settings_path);
    if config::settings_file_needs_migration(&settings_path) {
        let _ = config::save_settings(&settings_path, &settings);
    }

    let window_title = format!("OSRO Login Helper {VERSION_LABEL}");

    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(move |cx| {
            gpui_kit::init(cx);

            let (bounds, display_id) = resolve_startup_bounds(settings.window_bounds, cx);
            let options = WindowOptions {
                window_bounds: Some(bounds),
                display_id,
                is_resizable: true,
                is_minimizable: true,
                focus: true,
                ..TitleBar::window_options()
            };
            let _ = window_title;

            let storage_dir = storage_dir.clone();
            let settings = settings.clone();

            gpui_kit::open_window(options, cx, move |window, cx| {
                cx.new(|cx| ORLoginApp::new(window, cx, storage_dir, settings))
            })
            .expect("failed to open OSRO Login Helper window");
        });
}
