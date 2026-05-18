## ADDED Requirements

### Requirement: Kill process tree on Windows
The system SHALL terminate a process and all its descendants on Windows using `CreateToolhelp32Snapshot` to enumerate child processes and `TerminateProcess` to kill each one.

#### Scenario: Kill agent process tree
- **WHEN** a tmux session is removed and the agent process needs to be killed on Windows
- **THEN** the system enumerates all descendant processes of the target PID and terminates each one, starting from leaf processes

#### Scenario: Target process already exited
- **WHEN** `kill_process_tree` is called with a PID that no longer exists
- **THEN** the system returns without error

### Requirement: Suspend process tree on Windows
The system SHALL suspend all threads of a process and its descendants on Windows using `CreateToolhelp32Snapshot` with `TH32CS_SNAPTHREAD` to enumerate threads and `SuspendThread` to pause each one belonging to the target process tree.

#### Scenario: Pause agent during web UI scroll
- **WHEN** the web UI requests a process pause via the WebSocket handler on Windows
- **THEN** all threads of the target process tree are suspended

#### Scenario: Suspend already-suspended process
- **WHEN** `stop_process_tree` is called on a process that is already suspended
- **THEN** the system completes without error (idempotent)

### Requirement: Resume process tree on Windows
The system SHALL resume all threads of a process and its descendants on Windows using `ResumeThread` on each thread belonging to the target process tree.

#### Scenario: Resume paused agent
- **WHEN** the web UI requests a process resume via the WebSocket handler on Windows
- **THEN** all threads of the target process tree are resumed

### Requirement: Platform-gated compilation
The process management module SHALL use `#[cfg(windows)]` gates so that Windows-specific code only compiles on Windows targets, and Unix-specific code only compiles on Unix targets.

#### Scenario: Compile on Windows target
- **WHEN** building with `--target x86_64-pc-windows-gnu`
- **THEN** `src/process/windows.rs` is included and `src/process/macos.rs`/`src/process/linux.rs` are excluded

#### Scenario: Compile on Unix target
- **WHEN** building with a Unix target
- **THEN** existing `src/process/macos.rs` or `src/process/linux.rs` is included and `src/process/windows.rs` is excluded
