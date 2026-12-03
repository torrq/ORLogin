# ORLogin Agent Workspace & Knowledge Base

This directory contains persistent domain knowledge, reverse-engineered memory specifications, architectural rules, and agent skills for the **ORLogin** project.

## Directory Layout

- **[`knowledge/`](knowledge/)**:
  - [`architecture_and_security.md`](knowledge/architecture_and_security.md): Detailed specification of the cryptographic vault, in-memory protection, and process introspection.
  - [`decisions_and_learnings.md`](knowledge/decisions_and_learnings.md): Chronological record of architectural decisions, bugs resolved, and discoveries.
  - [`ro_memory_map.md`](knowledge/ro_memory_map.md): Authoritative virtual address table for OSRO Highrate (and Midrate) clients.
- **[`skills/`](skills/)**:
  - [`ro-client-login-automation/SKILL.md`](skills/ro-client-login-automation/SKILL.md): Comprehensive agent skill guide covering RO memory structures, login detection, window discovery, input simulation, and secure credential handling.

## Essential Invariants

1. **Security**: Never write plaintext passwords or encryption keys to disk, logs, or un-wiped memory.
2. **Elevated Execution**: Memory operations on `OSRO.exe` / `OsRO Midrate.exe` require Administrator privileges (embedded in [`ORLogin.manifest`](../ORLogin.manifest)).
3. **State Detection**: Never rely on stale name/map strings or legacy `0x010A2FB0` / `0x010DCCBC` pointers alone. Always check the verified `CModeMgr` in-game flags (`0x00E43F98`/`0x00E43F9C` on Highrate, `0x00BF3000`/`0x00BF3004` on Midrate) documented in [`ro_memory_map.md`](knowledge/ro_memory_map.md).
