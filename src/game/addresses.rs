/// Static memory addresses for OSRO clients.
/// Discovered via live memory diffing of OSRO Highrate (2018-06-21 client).

#[derive(Debug, Clone, Copy)]
pub struct ServerProfile {
    /// `false` while this server's memory layout has not been mapped yet. Clients of an unmapped
    /// server are listed but login typing is hard-blocked, because without a verified
    /// login-screen indicator we cannot guarantee credentials won't be typed into the game world.
    pub mapped: bool,
    pub label: &'static str,
    pub short_label: &'static str,
    pub process_name: &'static str,
    pub in_game_address: u32,
    pub mode_address: u32,
    pub online_address: u32,
    /// 1 when the player entity is spawned into the world (0 at login / char select).
    pub player_loaded_address: u32,
    pub login_focus_address: u32,
    /// Pointer to the currently focused `UIWindow` (`UIWindowMgr::focusWnd`); when set, its
    /// vtable is checked against `edit_ctrl_vtable` and `+0x84` (mask char) distinguishes
    /// User ID (`0`) from Password (`0x2A` / non-zero), even when both fields are empty.
    pub focus_wnd_address: u32,
    pub edit_ctrl_vtable: u32,
    pub name_address: u32,
    pub map_address: u32,
    pub char_slot_address: u32,
}

pub const HIGH_RATE: ServerProfile = ServerProfile {
    mapped: true,
    label: "Highrate",
    short_label: "HR",
    process_name: "OSRO.exe",
    // CModeMgr in-game flags (verified via ORMem on both in-game `ordeal_3-2` and logged-out clients):
    // 1 = in-game world (including instanced maps & teleports), 0 = login / char select (even after logout).
    // NOTE: 0x010A_2FB0 is a heap pointer that can stay non-zero after logout, and 0x010D_CCBC can
    // be 0 in instanced maps like `ordeal_3-2` / during teleports, so we use CModeMgr +0x58/+0x5C.
    in_game_address: 0x00E4_3F98,
    mode_address: 0,
    online_address: 0x00E4_3F9C,
    player_loaded_address: 0,
    login_focus_address: 0x0107_A13C, // fallback if focus_wnd_address unavailable
    focus_wnd_address: 0x00F3_3CB8,   // g_windowMgr.focusWnd -> UIEditCtrl (+0x84: 0=UserId, 0x2A=Password)
    edit_ctrl_vtable: 0x00CF_7C14,
    name_address: 0x010D_F5D8,
    map_address: 0x010D_856C,
    char_slot_address: 0x010D_F5F6,
};

/// Midrate (`OsRO Midrate.exe`): mapped via live ORMem inspection.
/// Note: `0x00E884B1` (u8) flips to `249` at Char Select and stays `249` after logging out,
/// so `0x00BF3000` / `0x00BF3004` (`0` at Login/Service Select/Char Select, `1` In-Game, `0` on
/// logout) are used for login-screen vs in-game detection.
pub const MID_RATE: ServerProfile = ServerProfile {
    mapped: true,
    label: "Midrate",
    short_label: "MR",
    process_name: "OsRO Midrate.exe",
    in_game_address: 0x00BF_3000,
    mode_address: 0,
    online_address: 0x00BF_3004,
    player_loaded_address: 0,
    login_focus_address: 0,
    focus_wnd_address: 0x00CE_6CB8,   // g_windowMgr.focusWnd -> UIEditCtrl (+0x84: 0=UserId, 0x2A=Password)
    edit_ctrl_vtable: 0x00AE_2D50,
    name_address: 0x00E9_1C00,
    map_address: 0x00E8_ABD4,
    char_slot_address: 0x00E9_1C1E,
};
