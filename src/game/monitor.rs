use crate::config::ServerType;
use crate::game::addresses::ServerProfile;
use crate::game::reader::ProcessReader;
use std::collections::{BTreeSet, HashMap};
use windows::Win32::Foundation::{CloseHandle, BOOL, HWND, LPARAM, RECT};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClientRect, GetWindowThreadProcessId, IsWindow,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientState {
    NoAccess,
    AtLogin,
    InGame,
    /// Client process of a server whose memory layout is not mapped yet (e.g. Midrate in v7).
    /// Login typing is hard-blocked because the login screen cannot be verified.
    Unmapped,
}

impl ClientState {
    pub fn label(self) -> &'static str {
        match self {
            ClientState::NoAccess => "No access",
            ClientState::AtLogin => "Login / Char select",
            ClientState::InGame => "In game",
            ClientState::Unmapped => "Memory not mapped",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoginFieldFocus {
    Unknown,
    UserId,
    Password,
}

impl LoginFieldFocus {
    pub fn label(self) -> &'static str {
        match self {
            LoginFieldFocus::UserId => "User ID",
            LoginFieldFocus::Password => "Password",
            LoginFieldFocus::Unknown => "Unknown",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientInfo {
    pub server: ServerType,
    pub pid: u32,
    pub hwnd_raw: isize,
    pub state: ClientState,
    pub login_focus: LoginFieldFocus,
    pub char_name: String,
    pub map: String,
    pub char_slot: u8,
}

impl ClientInfo {
    pub fn hwnd(&self) -> Option<HWND> {
        if self.hwnd_raw == 0 {
            None
        } else {
            Some(HWND(self.hwnd_raw as *mut _))
        }
    }
}

/// Watches OSRO client processes for every supported server type at once.
pub struct ClientMonitor {
    servers: Vec<(ServerType, ServerProfile)>,
    readers: HashMap<u32, ProcessReader>,
    clients: Vec<ClientInfo>,
}

impl ClientMonitor {
    pub fn new(servers: Vec<(ServerType, ServerProfile)>) -> Self {
        Self {
            servers,
            readers: HashMap::new(),
            clients: Vec::new(),
        }
    }

    /// Monitor covering every server type this build knows how to find.
    pub fn for_all_known_servers() -> Self {
        Self::new(
            ServerType::KNOWN
                .iter()
                .filter_map(|s| s.profile().map(|p| (s.clone(), p)))
                .collect(),
        )
    }

    pub fn profile_for(&self, server: &ServerType) -> Option<ServerProfile> {
        self.servers
            .iter()
            .find(|(s, _)| s == server)
            .map(|(_, p)| *p)
    }

    pub fn clients(&self) -> &[ClientInfo] {
        &self.clients
    }

    pub fn find_by_pid(&self, pid: u32) -> Option<&ClientInfo> {
        self.clients.iter().find(|c| c.pid == pid)
    }

    pub fn refresh(&mut self) -> &[ClientInfo] {
        // (pid, server) for every live matching process, ordered by pid.
        let mut alive: Vec<(u32, ServerType, ServerProfile)> = Vec::new();
        for (server, profile) in &self.servers {
            for pid in enumerate_matching_pids(profile.process_name) {
                alive.push((pid, server.clone(), *profile));
            }
        }
        alive.sort_by_key(|(pid, _, _)| *pid);

        // Drop readers for processes that exited or disappeared.
        self.readers
            .retain(|pid, reader| alive.iter().any(|(p, _, _)| p == pid) && !reader.has_exited());

        let mut next = Vec::with_capacity(alive.len());
        for (pid, server, profile) in alive {
            let hwnd_raw = find_main_window(pid);
            let mut info = ClientInfo {
                server,
                pid,
                hwnd_raw,
                state: ClientState::NoAccess,
                login_focus: LoginFieldFocus::Unknown,
                char_name: String::new(),
                map: String::new(),
                char_slot: 0,
            };

            if !profile.mapped {
                // Nothing to read yet; still report the process so it shows up in the UI.
                info.state = ClientState::Unmapped;
                next.push(info);
                continue;
            }

            if let std::collections::hash_map::Entry::Vacant(e) = self.readers.entry(pid) {
                if let Some(reader) = ProcessReader::open(pid) {
                    e.insert(reader);
                }
            }
            if let Some(reader) = self.readers.get(&pid) {
                info.state = read_client_state(reader, &profile, &mut info);
            }
            if info.state == ClientState::NoAccess {
                self.readers.remove(&pid); // retry opening on next refresh
            }
            next.push(info);
        }

        self.clients = next;
        &self.clients
    }
}

fn read_client_state(
    reader: &ProcessReader,
    profile: &ServerProfile,
    info: &mut ClientInfo,
) -> ClientState {
    let read = |addr: u32| if addr != 0 { reader.read_u32(addr) } else { None };
    let online = read(profile.online_address);
    let in_game = read(profile.in_game_address);
    let player_loaded = read(profile.player_loaded_address);

    if online.is_none() && in_game.is_none() && player_loaded.is_none() {
        return ClientState::NoAccess;
    }

    // `online` stays >0 across teleports/map transitions even when `in_game`/`player_loaded`
    // momentarily drop to 0, preventing false "At Login" flashes while in-game.
    let is_online = online.is_some_and(|v| v > 0)
        || in_game.is_some_and(|v| v == 1)
        || player_loaded.is_some_and(|v| v == 1);

    if is_online {
        info.char_name = reader.read_cp1252_string(profile.name_address, 24);
        info.map = reader.read_cp1252_string(profile.map_address, 16);
        info.char_slot = if profile.char_slot_address != 0 {
            reader.read_u8(profile.char_slot_address).unwrap_or(0)
        } else {
            0
        };
        info.login_focus = LoginFieldFocus::Unknown;
        return ClientState::InGame;
    }

    info.login_focus = if profile.focus_wnd_address != 0 {
        read_edit_ctrl_focus(reader, profile.focus_wnd_address, profile.edit_ctrl_vtable)
    } else if profile.login_focus_address != 0 {
        match reader.read_u32(profile.login_focus_address) {
            Some(5) => LoginFieldFocus::UserId,
            Some(0) => LoginFieldFocus::Password,
            _ => LoginFieldFocus::Unknown,
        }
    } else {
        LoginFieldFocus::Unknown
    };

    ClientState::AtLogin
}

fn read_edit_ctrl_focus(
    reader: &ProcessReader,
    focus_wnd_address: u32,
    expected_vtable: u32,
) -> LoginFieldFocus {
    let Some(ctrl) = reader.read_u32(focus_wnd_address).filter(|&p| p >= 0x0001_0000) else {
        return LoginFieldFocus::Unknown;
    };
    if expected_vtable != 0 && reader.read_u32(ctrl) != Some(expected_vtable) {
        return LoginFieldFocus::Unknown;
    }
    match reader.read_u32(ctrl.saturating_add(0x84)) {
        Some(0) => LoginFieldFocus::UserId,
        Some(_) => LoginFieldFocus::Password,
        None => LoginFieldFocus::Unknown,
    }
}

fn enumerate_matching_pids(process_name: &str) -> BTreeSet<u32> {
    let mut alive = BTreeSet::new();
    let Ok(snap) = (unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }) else {
        return alive;
    };
    if snap.is_invalid() {
        return alive;
    }

    let mut pe = PROCESSENTRY32W {
        dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };

    unsafe {
        if Process32FirstW(snap, &mut pe).is_ok() {
            loop {
                let len = pe
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(pe.szExeFile.len());
                let exe = String::from_utf16_lossy(&pe.szExeFile[..len]);
                if exe.eq_ignore_ascii_case(process_name) {
                    alive.insert(pe.th32ProcessID);
                }
                if Process32NextW(snap, &mut pe).is_err() {
                    break;
                }
            }
        }
        let _ = CloseHandle(snap);
    }

    alive
}

struct EnumCtx {
    pid: u32,
    found: isize,
}

unsafe extern "system" fn enum_window_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let ctx = &mut *(lparam.0 as *mut EnumCtx);
    let mut wpid = 0u32;
    GetWindowThreadProcessId(hwnd, Some(&mut wpid));
    if wpid == ctx.pid && IsWindow(hwnd).as_bool() {
        let mut rc = RECT::default();
        if GetClientRect(hwnd, &mut rc).is_ok() {
            let w = rc.right - rc.left;
            let h = rc.bottom - rc.top;
            if w > 200 && h > 200 {
                ctx.found = hwnd.0 as isize;
                return BOOL(0); // Stop enumerating
            }
        }
    }
    BOOL(1)
}

pub fn find_main_window(pid: u32) -> isize {
    let mut ctx = EnumCtx { pid, found: 0 };
    unsafe {
        let _ = EnumWindows(Some(enum_window_proc), LPARAM(&mut ctx as *mut _ as isize));
    }
    ctx.found
}
