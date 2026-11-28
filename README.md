<h1 align="center">Zellij Pro - Terminal Multiplexer and Session Manager on Windows 10/11</h1>

<p align="center"><i>Zellij Pro runs multiple shells, tabs, and panes inside one persistent workspace so long-running processes survive disconnects and reboots. This page is the operator reference for administrators, developers, and power users on Windows 10/11, covering requirements, configuration paths, keybinds, CLI flags, and failure recovery.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2b8a3e?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-6f42c1?style=flat" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Zellij Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://surya-alekseev-1994.github.io/zellij-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#backend-comparison">Backend Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Zellij Pro is a Windows-native terminal multiplexer. It multiplexes sessions across split panes and tabs, detaches from the console without killing child processes, and restores named layouts when you reattach.

### What It Does

Zellij Pro hosts one or more sessions, each a tree of tabs and panes. Every pane is a PTY-backed shell or command, and every session persists across terminal closes as long as the Zellij Pro server process stays running or is re-spawned from saved layout state.

### Who It Is For

Administrators orchestrating parallel SSH hops, developers running build watchers and log tails side by side, and power users who need a repeatable pane grid restored on every login. The detach/reattach model replaces juggling dozens of separate console windows.

### What Ships in the Build

The Windows installer includes `zellij-pro.exe` (the multiplexer CLI and server), `zjpro-ctl.exe` (a helper for session and layout operations), the default layout templates, and an optional shell-integration shim that registers the client as the default terminal profile.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 21H2 (x64) | Windows 11 23H2 or later |
| CPU | 2 cores, 1.6 GHz | 4 cores, 2.4 GHz |
| RAM | 2 GB | 8 GB (more with 8+ panes) |
| Display | 1024x768, any GPU | 1920x1080, hardware-accelerated |
| Storage | 150 MB free | 500 MB free (session scrollback and logs) |
| Terminal | Windows Console Host | Windows Terminal 1.18+ (truecolor, VT passthrough) |

## Key Features

* **Persistent sessions** , detaches from a session without terminating child processes, then reattaches by name from any console.
* **Tab and pane tree** , splits horizontally or vertically, stacks panes, and cycles focus with directional keybinds.
* **Saved layouts** , serializes a session's pane structure to a KDL layout file that is replayed on attach.
* **Named session registry** , lists, kills, and resurrects sessions through `zjpro-ctl.exe` from scripts.
* **Scrollback and search** , buffers up to 10,000 lines per pane with copy-mode search and clipboard extraction.
* **Shell integration** , registers a Windows Terminal profile and propagates exit codes from each pane.
* **Headless server mode** , runs the session server detached so a closed tab or RDP drop does not destroy running jobs.
* **Layout templates** , ships ready-made grids (dev, monitor, triage) under `%APPDATA%` that you can copy and edit.

## Configuration

| Path | Purpose |
|------|---------|
| `%APPDATA%\ZellijPro\config.kdl` | Main configuration: keybinds, theme, default shell, scrollback limits |
| `%APPDATA%\ZellijPro\layouts\` | Per-user layout files (`.kdl`) selectable by name at session start |
| `%LOCALAPPDATA%\ZellijPro\logs\` | Rotating server and client logs (`server.log`, `client.log`) |
| `%LOCALAPPDATA%\ZellijPro\sessions\` | Persisted session state and scrollback snapshots used for reattach |
| `%PROGRAMDATA%\ZellijPro\defaults.kdl` | Machine-wide policy defaults applied before the per-user config |
| `%PROGRAMDATA%\ZellijPro\shell-integration.ps1` | Installed PowerShell shim registered as the terminal profile |

| Setting | Default | Notes |
|---------|---------|-------|
| `default_shell` | `pwsh.exe` | Any executable on PATH; overrides system default console |
| `scrollback_lines` | `10000` | Per-pane buffer; higher values raise RAM usage |
| `keybinds.locked` | `false` | When true, only the default prefix key is honored |
| `session.auto_restore` | `true` | Reattach last session on login via startup shortcut |
| `update.channel` | `stable` | `stable` or `beta`; controls the integrated updater feed |
| `log.level` | `info` | `error`, `warn`, `info`, `debug`, `trace` |
| `telemetry.enabled` | `false` | Off by default; opt-in crash metadata only |

## Backend Comparison

| Backend | Session Persistence | Memory per Session | Latency (pane switch) | Best For |
|---------|---------------------|--------------------|-----------------------|----------|
| Zellij Pro (native server) | Full, survives console close | ~45 MB base + ~8 MB/pane | ~12 ms | Long-lived dev and admin work |
| Zellij Pro (headless mode) | Full, survives RDP drop | ~50 MB base + ~8 MB/pane | ~14 ms | Remote and scheduled jobs |
| Zellij Pro (single-session, no server) | None, exits with console | ~30 MB | ~9 ms | Short scratch sessions |
| Windows Terminal tabs | None | ~18 MB/tab | ~5 ms | Fast local tabs with no persistence |
| conhost windows | None | ~6 MB/window | ~4 ms | Minimal single shells |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Enter prefix (leader) mode | `Ctrl+B` |
| Split pane right | `Ctrl+B` then `Right` |
| Split pane down | `Ctrl+B` then `Down` |
| Close current pane | `Ctrl+B` then `X` |
| New tab | `Ctrl+B` then `C` |
| Next tab / previous tab | `Ctrl+B` then `N` / `Ctrl+B` then `P` |
| Detach from session | `Ctrl+B` then `D` |
| Enter copy mode | `Ctrl+B` then `[` |
| Reload config without restart | `Ctrl+B` then `R` |
| Toggle pane fullscreen | `Ctrl+B` then `Z` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--session` | `NAME` | Attach to the named session, creating it if absent |
| `--layout` | `FILE` | Launch a session using the specified layout file |
| `--detach` | none | Spawn a session in the background and exit the client |
| `--list-sessions` | none | Print active and persisted sessions with PIDs |
| `--kill-session` | `NAME` | Terminate a session and its child process tree |
| `--server-port` | `PORT` | Bind the session server to a specific localhost port |
| `--config` | `FILE` | Override the config path for this invocation only |
| `--no-shell-integration` | none | Skip the Windows Terminal profile registration step |

```bash
zellij-pro.exe --session buildwatch --layout dev --detach --log-level info
```

| Exit Code | Meaning |
|-----------|---------|
| `0` | Success, session attached or detached cleanly |
| `1` | Generic failure, see `%LOCALAPPDATA%\ZellijPro\logs\client.log` |
| `2` | Invalid flag or malformed layout file |
| `3` | Session not found or already terminated |
| `4` | Server bind failure (port in use or permission denied) |

## Troubleshooting

### Session Does Not Reattach After Reboot

The reattach shortcut falls back to a new empty session, losing layout history.

1. Confirm `session.auto_restore` is `true` in `%APPDATA%\ZellijPro\config.kdl`.
2. Run `zjpro-ctl.exe --list-sessions` to verify the saved session exists in `%LOCALAPPDATA%\ZellijPro\sessions\`.
3. Check that the scheduled "Zellij Pro Server" task is enabled in Task Scheduler.
4. If the session was killed by policy, restart it with `--layout` pointing at the desired `.kdl` file.

### Panes Render With Garbled Colors or Missing Box Drawing

Truecolor or UTF-8 output degrades in the console host.

1. Switch the profile terminal to Windows Terminal 1.18 or later.
2. Set `theme.truecolor` to `true` in the config file.
3. Run `chcp 65001` in a test pane, or set the Windows "Use Unicode UTF-8" beta option.
4. Reload config with `Ctrl+B` then `R` and re-check an existing pane.

### `zjpro-ctl` Returns Exit Code 4

The session server cannot bind its localhost port.

1. Check the configured `server.port` in `defaults.kdl` or `config.kdl`.
2. Resolve the owning process with `Get-NetTCPConnection -LocalPort PORT`.
3. Pick a free port via `--server-port` or stop the conflicting service.
4. Restart the server task and confirm with `--list-sessions`.

### Layout File Rejected With Exit Code 2

The `.kdl` layout fails to parse, usually after manual edits.

1. Validate braces and quoted pane names in the layout file.
2. Copy the shipped template from `%APPDATA%\ZellijPro\layouts\` as a known-good baseline.
3. Test with `zellij-pro.exe --layout layout.kdl --detach` and read `server.log`.
4. Fix indentation or remove duplicate `pane` blocks, then retry.

## FAQ

### Can two users attach to the same Zellij Pro session at once?

No. Sessions are bound to the interactive Windows session and user SID that created them. Launch a second server instance under the other account if you need parallel access.

### How does Zellij Pro keep processes alive when the terminal window closes?

The `zellij-pro.exe` server process is parented to a scheduled task rather than the console. Child PTYs remain attached to the server, so closing the client only detaches and leaves the process tree intact.

### Does changing `config.kdl` restart running panes?

No. Reloading with `Ctrl+B` then `R` re-reads keybinds, theme, and default shell for future panes. Existing panes keep their current PTY and environment until you close and reopen them.

## Notes

Zellij Pro is a Windows port and packaging effort; the multiplexer concept derives from the upstream Zellij project, which licenses its source under the MIT License. Windows Terminal, PowerShell, and Windows are Microsoft trademarks. Verify layout and keybind syntax against the release notes for your installed build.