## ADDED Requirements

### Requirement: Named pipe transport for cockpit IPC
The system SHALL use Windows named pipes at `\\.\pipe\aoe-cockpit-<session_id>` for cockpit worker communication on Windows, replacing Unix domain sockets.

#### Scenario: Cockpit worker connects on Windows
- **WHEN** a cockpit worker starts and attempts to connect to the daemon on Windows
- **THEN** it connects via the named pipe at `\\.\pipe\aoe-cockpit-<session_id>`

#### Scenario: Daemon listens for workers on Windows
- **WHEN** the cockpit daemon starts on Windows
- **THEN** it creates a named pipe server at `\\.\pipe\aoe-cockpit-<session_id>` and accepts incoming connections

### Requirement: Platform-abstracted IPC types
The system SHALL provide platform-abstracted type aliases for IPC listener and stream types, resolving to `UnixListener`/`UnixStream` on Unix and named pipe types on Windows.

#### Scenario: IPC code compiles on both platforms
- **WHEN** cockpit IPC code is compiled on either Windows or Unix
- **THEN** it uses the platform-appropriate transport type without conditional logic at call sites

### Requirement: Named pipe cleanup
The system SHALL not require explicit cleanup of named pipes on Windows (they are kernel objects that auto-close when all handles are dropped), unlike Unix sockets which must be unlinked.

#### Scenario: Daemon shuts down on Windows
- **WHEN** the cockpit daemon exits on Windows
- **THEN** the named pipe is automatically closed by the OS when the last handle is dropped
