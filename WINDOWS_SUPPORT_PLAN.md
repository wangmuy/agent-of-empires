# Windows Support Plan

AoE depends on tmux and POSIX process handling, so native Windows is not currently supported. However, with MSYS2 providing tmux and a POSIX-like environment, Windows support is feasible with targeted changes.

## Critical Compilation Blockers

### 1. `nix` crate is an unconditional dependency

**File:** `Cargo.toml:76`

The `nix` crate is POSIX-only and won't compile on any Windows target (`x86_64-pc-windows-msvc` or `x86_64-pc-windows-gnu`). Even under MSYS2, Rust targets Windows, so `cfg!(unix)` is `false`.

**Fix:** Move to `[target.'cfg(unix)'.dependencies]`:
```toml
[target.'cfg(unix)'.dependencies]
nix = { version = "0.31", features = ["signal", "process", "net", "fs", "resource"] }
```

### 2. `tokio::net::UnixListener` / `UnixStream` used unconditionally

**Files:**
- `src/cockpit/runner.rs:55`
- `src/cockpit/acp_client.rs:1136-1141`

Tokio doesn't expose Unix socket types on Windows targets.

**Fix:** Abstract IPC transport behind a trait or `cfg` gate; use named pipes (`tokio::net::windows::named_pipe`) or Win10+ AF_UNIX sockets on Windows.

## Major Runtime Blockers

### 3. No `src/process/windows.rs`

**File:** `src/process/mod.rs:13-16`

Fallbacks exist but are no-ops (return `None` or do nothing). Functions affected:
- `get_foreground_pid()` - returns `None`
- `kill_process_tree()` - does nothing
- `stop_process_tree()` - does nothing
- `continue_process_tree()` - does nothing

**Usage sites:**
- `src/tmux/terminal_session.rs:126` - kill processes when removing tmux session
- `src/tmux/session.rs:173` - same
- `src/server/ws.rs:1068,1104` - pause/resume agents during web UI scroll

### 4. Cockpit IPC is Unix sockets only

**File:** `src/cockpit/worker_registry.rs:153-157`

The entire agent communication layer uses `<app_dir>/cockpit-workers/<session_id>.sock`.

### 5. `setsid()` for process detachment

**Files:**
- `src/cli/serve.rs:661-672`
- `src/session/repo_config.rs:613-624`
- `src/cockpit/acp_client.rs:932-941`

No fallback for detaching daemon/runner processes on Windows.

### 6. Signal handling (`SIGTERM`/`SIGKILL`/`SIGSTOP`/`SIGCONT`)

**Files:**
- `src/cockpit/supervisor.rs:1159-1167, 1489-1497`
- `src/cockpit/worker_registry.rs:297-312`
- `src/cli/cockpit.rs:529-534, 547-566, 641-646`
- `src/server/cockpit_reconciler.rs:440-445`
- `src/cli/serve.rs:387, 663, 668, 738-756, 774`
- `src/server/tunnel.rs:399-401`

All `#[cfg(unix)]` with empty or no-op fallbacks.

### 7. `verify_pid_is_aoe()` relies on `/proc` and `ps`

**File:** `src/cli/serve.rs:352-369`

Uses `/proc/{pid}/cmdline` (Linux) or `ps -o command= -p <pid>` (macOS). Neither works on Windows.

## Moderate Blockers (Feature Degradation)

### 8. Sound playback (macOS/Linux only)

**File:** `src/sound/playback.rs:7-56`

Only supports `afplay` (macOS) and `paplay`/`aplay` (Linux).

### 9. Self-update assumes Unix paths and `sudo`

**File:** `src/update/install.rs`

Checks for `/nix/store/`, `~/.cargo/bin`, `/usr/local/bin`; calls `sudo mv` and `sudo chmod`.

### 10. `getrlimit`/`setrlimit` and `getifaddrs`

**File:** `src/server/mod.rs:339, 1240`

Used for raising file descriptor limits and discovering network interfaces.

## Windows Equivalents

| Unix API | Windows Equivalent | Rust Support |
|----------|-------------------|--------------|
| `kill(pid, SIGTERM)` | `TerminateProcess()` or `GenerateConsoleCtrlEvent(CTRL_C_EVENT)` | `windows-sys` crate |
| `kill_process_tree` (SIGKILL to group) | `Job Objects` + `TerminateJobObject()`, or enumerate via `CreateToolhelp32Snapshot` | `windows-sys` crate |
| `SIGSTOP`/`SIGCONT` (pause/resume) | `NtSuspendProcess`/`NtResumeProcess`, or `SuspendThread`/`ResumeThread` on all threads | `windows-sys` / `ntapi` crate |
| `setsid()` (detach process) | `CREATE_NEW_PROCESS_GROUP` + `DETACHED_PROCESS` flags in `CreateProcessW` | `std::os::windows::process::CommandExt::creation_flags()` |
| Unix domain sockets | Named pipes (`\\.\pipe\aoe-<session_id>`) or Win10+ AF_UNIX sockets | `tokio::net::windows::named_pipe` |
| `/proc/{pid}/cmdline` or `ps` | `QueryFullProcessImageNameW` + `CreateToolhelp32Snapshot` | `windows-sys` crate |
| `getifaddrs()` | `GetAdaptersAddresses` | `local-ip-address` crate (cross-platform) |
| `getrlimit`/`setrlimit` | Not applicable (Windows has no per-process FD limit in the same sense) | Skip or no-op |
| `afplay`/`paplay` (audio) | `PlaySound` Win32 API or PowerShell `[System.Media.SoundPlayer]` | `windows-sys` or `rodio` crate |

## Implementation Strategy

### Quick Path (no cockpit, ~2-3 hours)

1. Make `nix` a `cfg(unix)` dependency in `Cargo.toml`
2. Gate `pub mod cockpit` in `src/lib.rs` with `#[cfg(unix)]`
3. Gate cockpit-adjacent modules: `src/server/cockpit_reconciler.rs`, `src/server/cockpit_ws.rs`, `src/cli/cockpit.rs`, `src/tui/cockpit_view.rs`
4. Wrap remaining `nix` call sites in `#[cfg(unix)]` with no-op or skip fallbacks
5. Core TUI + tmux session management works if tmux is available via MSYS2

**What you lose:** cockpit (agent orchestration), sound, self-update, daemon detachment (runs in foreground), process tree kill, PID verification.

### Full Path (with cockpit, ~1-2 weeks)

1. Everything in Quick Path, but with real Windows implementations instead of no-ops
2. Add `src/process/windows.rs`:
   - `kill_process_tree`: use Job Objects or `CreateToolhelp32Snapshot` + `TerminateProcess`
   - `stop_process_tree`: `SuspendThread` on all threads of target process tree
   - `continue_process_tree`: `ResumeThread` on all threads
   - `get_foreground_pid`: may not be meaningful in tmux-over-MSYS2 context
3. Abstract cockpit IPC:
   - Define a transport trait (or `cfg`-switched module) for runner <-> daemon communication
   - Windows: use `tokio::net::windows::named_pipe` with path `\\.\pipe\aoe-cockpit-<session_id>`
   - Unix: keep existing Unix socket implementation
4. Replace signal-based process control:
   - `SIGTERM` to runner -> `GenerateConsoleCtrlEvent(CTRL_C_EVENT)` or `TerminateProcess`
   - `setsid` -> `CREATE_NEW_PROCESS_GROUP | DETACHED_PROCESS` creation flags
5. Replace `verify_pid_is_aoe()`:
   - Use `QueryFullProcessImageNameW` to check if a PID is running `aoe.exe`
6. Replace `getifaddrs` with `local-ip-address` crate (cross-platform)
7. Skip `setrlimit` on Windows (no-op)
8. Sound: use `rodio` crate or Windows `PlaySound` API

### MSYS2 Considerations

- Rust still targets `windows` even when compiled/run under MSYS2
- `cfg!(unix)` is always `false`; `cfg!(target_os = "windows")` is always `true`
- tmux runs natively in MSYS2's POSIX layer, accessible from Windows processes via the `tmux` binary on PATH
- MSYS2 path translation (e.g., `/home/user` vs `C:\msys64\home\user`) may need handling for tmux socket paths
