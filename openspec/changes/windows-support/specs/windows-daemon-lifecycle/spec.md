## ADDED Requirements

### Requirement: Process detachment on Windows
The system SHALL detach daemon and runner processes on Windows using `CREATE_NEW_PROCESS_GROUP | DETACHED_PROCESS` creation flags via `std::os::windows::process::CommandExt::creation_flags()`, replacing Unix `setsid()`.

#### Scenario: Start aoe serve in background
- **WHEN** `aoe serve` is launched in daemon mode on Windows
- **THEN** the process is detached from the parent console using Windows creation flags

#### Scenario: Parent terminal closes
- **WHEN** the terminal that launched `aoe serve` is closed
- **THEN** the daemon continues running because it is in a separate process group

### Requirement: PID verification on Windows
The system SHALL verify that a stored PID belongs to an `aoe.exe` process on Windows using `OpenProcess` + `QueryFullProcessImageNameW`, replacing `/proc` and `ps`-based verification.

#### Scenario: Valid aoe daemon PID
- **WHEN** `verify_pid_is_aoe()` is called with a PID running `aoe.exe` on Windows
- **THEN** verification succeeds

#### Scenario: Stale PID (process exited or different binary)
- **WHEN** `verify_pid_is_aoe()` is called with a PID that is not running `aoe.exe`
- **THEN** verification fails and the stale PID file is cleaned up

### Requirement: Signal-equivalent process termination
The system SHALL send termination signals to daemon/runner processes on Windows using `GenerateConsoleCtrlEvent(CTRL_C_EVENT)` for graceful shutdown (replacing `SIGTERM`) and `TerminateProcess` for forced kill (replacing `SIGKILL`).

#### Scenario: Graceful daemon shutdown
- **WHEN** `aoe serve --stop` is executed on Windows
- **THEN** the system sends `CTRL_C_EVENT` to the daemon's process group for graceful shutdown

#### Scenario: Force kill unresponsive daemon
- **WHEN** the daemon does not exit within the timeout after graceful shutdown attempt
- **THEN** the system calls `TerminateProcess` to force-kill it

### Requirement: Nix crate conditional compilation
The system SHALL declare the `nix` crate as a `[target.'cfg(unix)'.dependencies]` dependency so it is not compiled on Windows targets.

#### Scenario: Cargo.toml dependency resolution on Windows
- **WHEN** `cargo build` is run on a Windows target
- **THEN** the `nix` crate is not included in the dependency tree

#### Scenario: Cargo.toml dependency resolution on Unix
- **WHEN** `cargo build` is run on a Unix target
- **THEN** the `nix` crate is included and available as before
