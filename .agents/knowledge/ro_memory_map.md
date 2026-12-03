# Ragnarok Online (OSRO) Memory Map Reference

## Client Executable Information
- Target: `OSRO.exe` (Oldschool RO Highrate)
- Architecture: 32-bit x86 PE (TimeDateStamp: 2018-06-21)
- Base Address: `0x00400000` (Image size: `0x02299000`)
- ASLR: Disabled in the client binary, allowing fixed virtual address dereferencing.

## Verified Highrate Address Offsets

| Property | Virtual Address | Type | Verified Behavior |
|---|---|---|---|
| `InGameAddress` | `0x00E43F98` | uint32 | **`1`** when in-game (including instanced maps like `ordeal_3-2` & teleports). **`0`** at login / char select, even after logout. |
| `OnlineAddress` | `0x00E43F9C` | uint32 | **`1`** when in-game (companion `CModeMgr` flag). **`0`** at login / char select, even after logout. |
| `LegacyOnlinePtr` | `0x010A2FB0` | uint32 | Heap pointer; can stay non-zero after logging out — do **not** use for ORLogin login-screen detection. |
| `LegacyInGame` | `0x010DCCBC` | uint32 | Drops to `0` in instanced maps (`ordeal_3-2`, `prt_q`) and during teleports. |
| `FocusWndPtr` | `0x00F33CB8` | uint32* | `g_windowMgr.focusWnd` -> focused `UIEditCtrl` (`vtable = 0x00CF7C14`). `+0x84` is mask char (`0` = User ID, `0x2A` = Password). Works even when fields are empty. |
| `LoginFocusAddress` | `0x0107A13C` | uint32 | Legacy fallback: active input text length (`5` when User ID `"tgr12"` focused, `0` when Password focused). |
| `PlayerLoaded` | `0x010DFAEC` | uint32 | Stays `1` after logging out to the login screen — do **not** use for ORLogin login-screen detection. |
| `NameAddress` | `0x010DF5D8` | char[24] | Character name in ANSI (CP-1252 / Western). |
| `MapAddress` | `0x010D856C` | char[16] | Current map name (e.g. `prt_q`, `prontera`). |
| `CharSlotAddress`| `0x010DF5F6` | uint8 | Currently selected character slot (0-indexed byte, offset `+0x1E` from `NameAddress`). |

## Verified Midrate Address Offsets (`OsRO Midrate.exe`)

| Property | Virtual Address | Type | Verified Behavior |
|---|---|---|---|
| `InGameAddress` | `0x00BF3000` | uint32 | **`1`** when in-game world. **`0`** at Login, Service Select, Char Select, and after logging back out. |
| `OnlineAddress` | `0x00BF3004` | uint32 | **`1`** when in-game world. **`0`** at Login, Service Select, Char Select, and after logging back out. |
| `GameModePtr` | `0x00BF2FAC` | uint32 | `CMode` pointer (`+0x04` = current `.rsw` name, e.g. `login.rsw` at login/char select). |
| `NameAddress` | `0x00E91C00` | char[24] | Character name in ANSI (CP-1252). Stale after logout. |
| `MapAddress` | `0x00E8ABD4` | char[16] | Current map name (e.g. `morocc`). Stale after logout. |
| `CharSlotAddress` | `0x00E91C1E` | uint8 | Currently selected character slot (`+0x1E` from `NameAddress`). |
| `FocusWndPtr` | `0x00CE6CB8` | uint32* | `g_windowMgr.focusWnd` -> focused `UIEditCtrl` (`vtable = 0x00AE2D50`). `+0x84` is mask char (`0` = User ID, `0x2A` = Password), `+0xD8` is text buffer ptr. Works even when fields are empty. |
| `ActiveInputLen` | `0x00E2CCA4` | uint32 | Focused edit control's text length (`0x00E2CC94` is its SSO string buffer, `+0x14` = capacity `0x0F`). Not safe alone as a field-focus flag when User ID is empty. |
| `LegacyInGameByte` | `0x00E884B1` | uint8 | **`0`** before first login, **`249` (`0xF9`)** at Char Select and In-Game, and **stays `249`** after logging out — do **not** use for ORLogin login-screen detection. |
