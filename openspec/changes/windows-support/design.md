## Context

AoE is a tmux-based agent orchestration tool built with deep POSIX assumptions: the `nix` crate for signals/process control, Unix domain sockets for IPC, `setsid()` for daemon detachment, and `/proc` or `ps` for process inspection. These prevent compilation on Windows targets entirely.

The target environment is Windows + MSYS2, where tmux is available as a native MSYS2 package. Rust compiles to `x86_64-pc-windows-gnu` (or `msvc`), so `cfg!(unix)` is always `false` and `cfg!(windows)` is always `true`, even when running inside an MSYS2 shell.

## Goals / Non-Goals

**Goals:**
- AoE compiles on Windows targets (`x86_64-pc-windows-gnu`)
- Core TUI + tmux session management works under MSYS2
- Cockpit (agent orchestration) works via Windows named pipes
- Process lifecycle management (kill, pause, resume) works natively
- Daemon mode (`aoe serve`) works with proper detachment and PID management

**Non-Goals:**
- Supporting Windows without MSYS2 (tmux is required)
- Supporting Windows Terminal / PowerShell-only environments
- Full feature parity on day one (sound, self-update can degrade gracefully)
- Supporting `x86_64-pc-windows-msvc` target (GNU target preferred for MSYS2 compatibility)

## Decisions

### 1. Platform abstraction via `cfg` gates (not runtime detection)

Use `#[cfg(unix)]` / `#[cfg(windows)]` compile-time gates rather than runtime OS detection. This matches the existing pattern in `src/process/mod.rs` and keeps platform-specific code isolated.

**Alternatives considered:**
- Runtime detection with `std::env::consts::OS`: rejected because many APIs (Unix sockets, `nix` crate types) don't exist at all on Windows targets.

### 2. Named pipes for cockpit IPC on Windows

Use `tokio::net::windows::named_pipe` with paths like `\\.\pipe\aoe-cockpit-<session_id>` instead of Unix domain sockets.

**Alternatives considered:**
- Win10+ AF_UNIX sockets: available but less idiomatic on Windows and requires WSL-adjacent features that may not be present in all MSYS2 setups.
- TCP localhost: works but exposes ports and requires auth handling that Unix sockets avoid.

### 3. IPC transport abstraction

Create a thin `src/cockpit/transport.rs` module with platform-specific implementations behind `cfg` gates rather than a trait object. Both sides (listener and stream) get type aliases that resolve to the platform type.

**Alternatives considered:**
- Full trait-based abstraction: over-engineered for two platforms with identical semantics.
- Separate binaries per platform: rejected; one codebase is simpler.

### 4. Process management via `windows-sys` crate

Use `windows-sys` (raw FFI bindings) for `TerminateProcess`, `CreateToolhelp32Snapshot`, `SuspendThread`/`ResumeThread`, and `QueryFullProcessImageNameW`.

**Alternatives considered:**
- `windows` crate (COM-style): heavier dependency, more ergonomic but not needed for these low-level calls.
- `ntapi` crate for `NtSuspendProcess`: simpler for whole-process suspend but uses undocumented APIs.

### 5. Daemon detachment via `CREATE_NEW_PROCESS_GROUP | DETACHED_PROCESS`

Use `std::os::windows::process::CommandExt::creation_flags()` with these flags when spawning daemon/runner processes, replacing `setsid()`.

### 6. Cross-platform network interface discovery

Replace `nix::ifaddrs::getifaddrs()` with the `local-ip-address` crate which already handles Windows, macOS, and Linux.

### 7. Incremental approach: Quick Path first, then Full Path

Ship compilation + basic TUI/tmux first (gating cockpit behind `cfg(unix)`), then follow with full Windows implementations. This gets Windows users running faster while the more complex IPC and process work is completed.

## Risks / Trade-offs

- **[MSYS2 path translation]** → tmux socket paths and working directories may differ between MSYS2 POSIX paths and Windows native paths. Mitigation: use `cygpath` or detect MSYS2 environment and translate as needed.
- **[Process tree semantics differ]** → Windows doesn't have process groups in the Unix sense; Job Objects are the closest equivalent but require processes to be assigned at creation. Mitigation: use `CreateToolhelp32Snapshot` to walk the process tree for kill/suspend, which works on already-running processes.
- **[Named pipe permissions]** → Named pipes have different security semantics than Unix socket file permissions. Mitigation: use default security attributes (creator-only access) which is sufficient for single-user scenarios.
- **[Suspend/resume granularity]** → `SuspendThread`/`ResumeThread` operates per-thread, requiring enumeration. Mitigation: enumerate threads via `CreateToolhelp32Snapshot` with `TH32CS_SNAPTHREAD` and filter by owning PID.
