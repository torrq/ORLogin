# OSRO Login Helper (ORLogin)

A secure, high-performance login helper for **Oldschool Ragnarok Online (OSRO)**, built specifically for Highrate (and Midrate).

---

<img width="887" height="666" alt="image" src="https://github.com/user-attachments/assets/efb5c91f-6562-4649-9681-bcfcd7958322" />

<img width="887" height="666" alt="image" src="https://github.com/user-attachments/assets/d965341b-d6fb-46b5-95d4-b12a9747b58f" />


## Features

- **Encrypted Local Vault (Payload v3)**:
  - Saved accounts and passwords are encrypted with **AES-256-GCM** using keys derived via **PBKDF2-HMAC-SHA256** (600,000 iterations via Windows CNG `bcrypt.dll`) with cryptographic random salt and per-save nonces.
  - Zero plaintext on disk. The vault file (`ORLogin.vault`) is atomically replaced upon save with automated `.bak` backups (and `.pre-v7.bak` backups when auto-migrating v1/v2 vaults to v3).
  - **Authenticated Security Settings**: Key delays (`enter_delay_ms` default `475` ms), input injection methods, auto-lock timeouts, and safety configurations are cryptographically authenticated and encrypted inside the vault payload. Plaintext `ORLogin.settings.json` (v7) stores only cosmetic/startup preferences (theme, hotkeys, sort/server grouping, auto-hide timeout, capture exclusion, and window bounds).
  - Per-account **Server Type** (`HR` / `MR` / custom) and optional **per-account global hotkey** stored encrypted inside the vault.
  - Minimum 8-character master password policy enforced with visual strength estimation, with password rotation inside Settings (`Change Password` tab).
  - Automatic rotation backup cleanup: updating the master password immediately refreshes `.bak` with new ciphertext, ensuring no stale old-key ciphertexts linger on disk.
- **In-Memory Hardening**:
  - Master keys and decrypted passwords reside only in non-pageable `VirtualLock` memory pages, wiped using `SecureZeroMemory` immediately after use.
  - Sensitive strings are shielded in RAM with Windows DPAPI (`CryptProtectMemory`) until the exact moment of transmission.
- **Targeting & Typing Safety**:
  - **In-Game Lockout**: Unconditionally blocks typing whenever a client is detected in-game (displaying the character name and current map), preventing accidental credential leaks into game chat or trade windows.
  - **Dynamic Focus Guard**: When using hardware `SendInput`, the background typer validates that the game client is actively in the foreground before dispatching each character. If focus shifts away (e.g. user clicks another window or notification steals focus), typing is aborted immediately and memory buffers are purged.
  - **Process Identity Pinning**: Validates process image name (`OSRO.exe` / `OsRO Midrate.exe`) via `QueryFullProcessImageNameW` before dispatching any credentials.
- **Binary Hardening & Exploit Mitigations**:
  - **DLL Hijacking Immunity**: Calls `SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32)` and safe search path modes at startup; PE header contains `/DEPENDENTLOADFLAG:0x800` to prevent malicious DLL planting in application folders.
  - **Advanced Process Mitigations**: Compiled with Control Flow Guard (`/guard:cf`), Shadow Stack compatibility (`/CETCOMPAT`), High-Entropy ASLR (`/HIGHENTROPYVA`, `/DYNAMICBASE`), and Data Execution Prevention (`/NXCOMPAT`).
  - **Single-Instance Enforcement**: Named local mutex (`ORLogin_SingleInstance_Mutex`) ensures only one instance runs at a time, automatically focusing and restoring the existing window if launched again.
- **Real-Time Client Memory Awareness (Highrate & Midrate)**:
  - Non-invasive `ReadProcessMemory` inspection reads verified `CModeMgr` in-game flags (`0x00E43F98`/`0x00E43F9C` on HR; `0x00BF3000`/`0x00BF3004` on MR), character name, character slot, and current map name (see [`.agents/knowledge/ro_memory_map.md`](.agents/knowledge/ro_memory_map.md)).
  - Reliably distinguishes **Login Screen / Char Select** from **In-Game World**, overcoming the un-zeroed string memory trap common to RO clients.
- **Safe Hotkeys & Account Navigation**:
  - Configurable global Login hotkey (defaults to `Ctrl + Shift + L`), plus optional **Next Account**, **Previous Account**, and **per-account** global hotkeys.
  - Keyboard Up/Down arrow traversal through the account list (when accounts are visible) and unique `Server` column click behavior that flips HR/MR grouping without changing the active `Label`/`Username` sort.
  - Precondition checks ensure credentials are only typed when the target client is sitting at the login screen.
- **Flexible Login Sequences & Focus Alignment**:
  - `ID + Tab + Password + Enter x2` (with optional automatic ID field clearing via `VK_END` + 24x `VK_BACK`).
  - **Memory Focus Auto-Alignment**: Reads live `g_windowMgr.focusWnd` -> `UIEditCtrl` (`0x00F33CB8` HR; `0x00CE6CB8` MR; `+0x84` mask char); if the client has the Password field focused, automatically sends a <kbd>Tab</kbd> to align back to User ID before typing.
  - **Double Return Sequence**: Hits Return twice (using `SendInput` `VK_RETURN` when foreground or `PostMessageW` + `WM_CHAR '\r'` when background, with configurable pause) to submit credentials and confirm the server prompt.
  - **Tabbed Settings Modal**: Organized into `Input & Sequence`, `Timing & Delays`, and `Change Password` tabs, with **Reset to Defaults** also restoring the default centered `960×720` window size and position.
  - `Password only + Enter x2` (for users leveraging the client's native "Save ID" option).
  - Supports both queue-based `PostMessageW` (works unfocused) and hardware `SendInput` methods with configurable key delays.
- **Modern Themes, Window Persistence & Native Typography**:
  - Instant toggle button supporting high-contrast dark theme and clean light theme with vector SVG icons.
  - Remembers window size, position, display, and maximized state across restarts in `ORLogin.settings.json`.
  - Full UTF-8 and CP-1252 symbol coverage (including `™` Trademark sign in character names) rendered with Windows Segoe UI.
  - Integrates with Windows 10/11 immersive title bar dark mode.
- **Privacy & Workstation Security**:
  - Automatically locks the vault and purges keys from RAM when your Windows session locks (`WTS_SESSION_LOCK` / `Win + L`).
  - One-click vector padlock icon to instantly lock the vault, plus a manual **Hide / Show** accounts toggle and configurable **Auto-hide accounts** inactivity/unfocus timer (`5–300s`, off by default).
  - Configurable idle auto-lock timer.
  - Optional window display protection (`WDA_EXCLUDEFROMCAPTURE`) to prevent screen capture / streaming leaks on OBS and Discord (disabled by default).
  - Progressive rate-limiting delay on failed master password attempts.
- **Pure-Rust Native Desktop UI (`gpui-kit` / `gpui-fast`)**:
  - Built in Rust with `gpui-kit` (`gpui-fast` GPU rendering) and statically linked CRT (`+crt-static`). Zero webview, Node, or external DLL runtime dependencies.
  - Legacy C++17 / Dear ImGui source is archived under [`legacy/`](legacy/).

---

## Standard vs. Portable Mode

ORLogin supports both standard installed usage and fully portable USB drive execution:

### 1. Standard Mode (Default)
- **Vault & Settings Path**: `%LOCALAPPDATA%\ORLogin\`
- **Automatic Migration**: If upgrading from an older version that stored files in the application folder, ORLogin automatically migrates `ORLogin.vault`, `ORLogin.vault.bak`, and `ORLogin.settings.json` to `%LOCALAPPDATA%\ORLogin\` on first launch.
- **Security Advantage**: Vault files reside in your personal Windows user profile, preventing unprivileged users or shared folder guests from accessing the encrypted vault.

### 2. Portable Mode
- **Vault & Settings Path**: The same folder as `orlogin.exe`.
- **How to Activate at Runtime**:
  Simply create an empty file named `portable.flag` in the same directory as `orlogin.exe`.
  When detected, ORLogin reads and writes `ORLogin.vault` and `ORLogin.settings.json` strictly in the executable folder. The bottom status bar will display `[Portable]` to confirm portable mode is active.
- **How to Build Portable by Default**:
  Compile with `--features portable`.

---

## Requirements

- **Operating System**: Windows 7 SP1, 8, 8.1, 10, or 11 (x64) with OpenGL 2.0+ GPU drivers.
- **Privileges**: Run as **Administrator** (required to read memory and send window messages to elevated game clients; enforced via embedded application manifest).
- **Toolchain (to build from source)**: Rust (`x86_64-pc-windows-msvc` toolchain) + MSVC linker.

---

## Building from Source

### Standard Build
```cmd
cargo build --release
```
The compiled binary will be placed at `target\release\orlogin.exe`.

### Portable Release Build
To compile a binary that defaults to portable mode without requiring `portable.flag`:
```cmd
cargo build --release --features portable
```

### Unit Tests
```cmd
cargo test
```

---

## Documentation & Knowledge Base

Detailed architectural decisions, reverse-engineered memory specifications, and agent skills are documented in the [`.agents/`](.agents/) directory:
- [`.agents/skills/ro-client-login-automation/SKILL.md`](.agents/skills/ro-client-login-automation/SKILL.md): Complete guide on RO memory structures, login detection, window discovery, and secure credential handling.
- [`.agents/knowledge/decisions_and_learnings.md`](.agents/knowledge/decisions_and_learnings.md): Reverse-engineering notes and discovered invariants.
- [`.agents/knowledge/ro_memory_map.md`](.agents/knowledge/ro_memory_map.md): Authoritative virtual address table for OSRO clients.
