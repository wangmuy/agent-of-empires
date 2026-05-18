## Why

AoE depends on tmux and POSIX process handling (`nix` crate, Unix sockets, signals), so it cannot compile or run on Windows targets. Since MSYS2 provides tmux and a POSIX-like environment, Windows support is feasible with targeted changes to platform-specific code. This opens AoE to Windows developers who use MSYS2 as their terminal environment.

## What Changes

- **BREAKING**: The `nix` crate becomes a `cfg(unix)`-only dependency instead of unconditional
- Add `src/process/windows.rs` with native Windows process management (kill, suspend, resume)
- Abstract cockpit IPC transport to support both Unix sockets and Windows named pipes
- Replace `setsid()` process detachment with Windows `CREATE_NEW_PROCESS_GROUP | DETACHED_PROCESS` flags
- Replace Unix signal handling (`SIGTERM`/`SIGKILL`/`SIGSTOP`/`SIGCONT`) with Windows equivalents (`TerminateProcess`, `GenerateConsoleCtrlEvent`, `SuspendThread`/`ResumeThread`)
- Replace `verify_pid_is_aoe()` with `QueryFullProcessImageNameW` on Windows
- Replace `getifaddrs` with cross-platform `local-ip-address` crate
- Add Windows sound playback support (or skip gracefully)
- Handle MSYS2 path translation for tmux socket paths
- Skip `setrlimit` on Windows (no-op)

## Capabilities

### New Capabilities
- `windows-process-management`: Native Windows process tree operations (kill, suspend, resume) using Win32 APIs
- `windows-ipc-transport`: Named pipe-based IPC for cockpit communication on Windows
- `windows-daemon-lifecycle`: Process detachment, PID verification, and daemon management on Windows

### Modified Capabilities

## Impact

- **Cargo.toml**: `nix` moves to `[target.'cfg(unix)'.dependencies]`; add `windows-sys` and `local-ip-address` crates
- **src/process/**: New `windows.rs` module with full process control implementation
- **src/cockpit/**: IPC abstraction layer; `runner.rs`, `acp_client.rs`, `worker_registry.rs` refactored
- **src/cli/serve.rs**: Daemon detachment and PID verification rewritten with platform gates
- **src/server/mod.rs**: `getifaddrs` replaced with cross-platform alternative; `setrlimit` no-op on Windows
- **src/sound/**: Windows playback or graceful skip
- **src/update/install.rs**: Self-update logic needs Windows path handling

## Known Limitations on Windows (post-implementation)

- **Self-update**: not supported (assumes Unix paths, `sudo`, `chmod`)
- **Sound playback**: graceful skip only; no guaranteed equivalent
- **`get_foreground_pid()`**: returns `None`; not meaningful in tmux-over-MSYS2 context
- **MSVC target**: only `x86_64-pc-windows-gnu` is supported; `msvc` is a non-goal
- **Running without MSYS2**: not possible; tmux is a hard requirement
