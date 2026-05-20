## 1. Dependency and Compilation Fixes

- [x] 1.1 Move `nix` crate to `[target.'cfg(unix)'.dependencies]` in Cargo.toml
- [x] 1.2 Add `windows-sys` crate with required features to `[target.'cfg(windows)'.dependencies]`
- [x] 1.3 Add `local-ip-address` crate as unconditional dependency (replacing platform-specific `getifaddrs`)
- [x] 1.4 Gate all `use nix::` imports with `#[cfg(unix)]` across the codebase (already done upstream)
- [x] 1.5 Gate `tokio::net::UnixListener`/`UnixStream` usage with `#[cfg(unix)]` in cockpit modules (handled via transport abstraction)

## 2. Process Management (windows.rs)

- [x] 2.1 Create `src/process/windows.rs` with module structure and platform gate in `src/process/mod.rs`
- [x] 2.2 Implement `kill_process_tree()` using `CreateToolhelp32Snapshot` + `TerminateProcess`
- [x] 2.3 Implement `stop_process_tree()` using thread enumeration + `SuspendThread`
- [x] 2.4 Implement `continue_process_tree()` using thread enumeration + `ResumeThread`
- [x] 2.5 Implement `get_foreground_pid()` (return `None` or best-effort for MSYS2 context)

## 3. IPC Transport Abstraction

- [x] 3.1 Create `src/cockpit/transport.rs` with platform type aliases (UnixListener/UnixStream on Unix, named pipe on Windows)
- [x] 3.2 Implement Windows named pipe listener at `\\.\pipe\aoe-cockpit-<session_id>`
- [x] 3.3 Implement Windows named pipe client connection
- [x] 3.4 Refactor `src/cockpit/runner.rs` to use transport abstraction instead of direct Unix socket
- [x] 3.5 Refactor `src/cockpit/acp_client.rs` to use transport abstraction
- [x] 3.6 Refactor `src/cockpit/worker_registry.rs` to use transport abstraction

## 4. Daemon Lifecycle

- [x] 4.1 Add Windows process detachment in `src/cli/serve.rs` using `CREATE_NEW_PROCESS_GROUP | DETACHED_PROCESS` creation flags
- [x] 4.2 Implement `verify_pid_is_aoe()` for Windows using `OpenProcess` + `QueryFullProcessImageNameW`
- [x] 4.3 Add Windows daemon stop logic using `GenerateConsoleCtrlEvent` with `TerminateProcess` fallback
- [x] 4.4 Replace `setsid()` calls in `src/session/repo_config.rs` and `src/cockpit/acp_client.rs` with Windows creation flags

## 5. Signal Handling Replacement

- [x] 5.1 Gate signal handling in `src/cockpit/supervisor.rs` with `#[cfg(unix)]` and add Windows equivalents (already gated upstream)
- [x] 5.2 Gate signal handling in `src/cli/cockpit.rs` with `#[cfg(unix)]` and add Windows equivalents (already gated upstream)
- [x] 5.3 Gate signal handling in `src/server/cockpit_reconciler.rs` and `src/server/tunnel.rs`
- [x] 5.4 Replace `SIGTERM`/`SIGKILL` in `src/cli/serve.rs` with Windows termination APIs

## 6. Platform Utilities

- [x] 6.1 Replace `getifaddrs` in `src/server/mod.rs` with `local-ip-address` crate
- [x] 6.2 Make `setrlimit` call in `src/server/mod.rs` a no-op on Windows (already has cfg(not(unix)) no-op)
- [x] 6.3 Add graceful degradation for sound playback on Windows (skip or use `PlaySound`)
- [x] 6.4 Handle MSYS2 path translation for tmux socket paths if needed (not needed; tmux manages its own sockets)

## 7. Build Verification

- [x] 7.1 Verify `cargo build` succeeds on `x86_64-pc-windows-gnu` target
- [x] 7.2 Verify `cargo clippy` passes on Windows target
