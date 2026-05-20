use std::mem::zeroed;

use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32First, Process32Next, Thread32First, Thread32Next,
    PROCESSENTRY32, TH32CS_SNAPPROCESS, TH32CS_SNAPTHREAD, THREADENTRY32,
};
use windows_sys::Win32::System::Threading::{
    OpenProcess, OpenThread, ResumeThread, SuspendThread, TerminateProcess, PROCESS_TERMINATE,
    THREAD_SUSPEND_RESUME,
};

pub fn get_foreground_pid(_shell_pid: u32) -> Option<u32> {
    None
}

pub fn collect_pid_tree(root: u32) -> Vec<u32> {
    let mut result = vec![root];
    let snap = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if snap == INVALID_HANDLE_VALUE {
        return result;
    }

    let mut entry: PROCESSENTRY32 = unsafe { zeroed() };
    entry.dwSize = std::mem::size_of::<PROCESSENTRY32>() as u32;

    if unsafe { Process32First(snap, &mut entry) } == 0 {
        unsafe { CloseHandle(snap) };
        return result;
    }

    let mut found = true;
    while found {
        result.reserve(1);
        found = false;
        let prev_len = result.len();
        unsafe {
            let mut e: PROCESSENTRY32 = zeroed();
            e.dwSize = std::mem::size_of::<PROCESSENTRY32>() as u32;
            if Process32First(snap, &mut e) != 0 {
                loop {
                    if result[..prev_len].contains(&e.th32ParentProcessID)
                        && !result.contains(&e.th32ProcessID)
                    {
                        result.push(e.th32ProcessID);
                        found = true;
                    }
                    if Process32Next(snap, &mut e) == 0 {
                        break;
                    }
                }
            }
        }
    }

    unsafe { CloseHandle(snap) };
    result
}

pub fn kill_process_tree(pid: u32) {
    let pids = collect_pid_tree(pid);
    tracing::debug!(
        target: "process.tree",
        descendants = ?pids,
        "killing process tree"
    );

    for &p in pids.iter().rev() {
        tracing::debug!(target: "process.signal", pid = p, "terminating process");
        unsafe {
            let handle = OpenProcess(PROCESS_TERMINATE, 0, p);
            if !handle.is_null() {
                TerminateProcess(handle, 1);
                CloseHandle(handle);
            }
        }
    }
}

pub fn stop_process_tree(pid: u32) {
    let pids = collect_pid_tree(pid);
    tracing::debug!(
        target: "process.tree",
        descendants = ?pids,
        "suspending process tree"
    );
    for &p in pids.iter().rev() {
        suspend_process_threads(p);
    }
}

pub fn continue_process_tree(pid: u32) {
    let pids = collect_pid_tree(pid);
    tracing::debug!(
        target: "process.tree",
        descendants = ?pids,
        "resuming process tree"
    );
    for &p in pids.iter().rev() {
        resume_process_threads(p);
    }
}

fn suspend_process_threads(pid: u32) {
    let snap = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) };
    if snap == INVALID_HANDLE_VALUE {
        return;
    }

    let mut entry: THREADENTRY32 = unsafe { zeroed() };
    entry.dwSize = std::mem::size_of::<THREADENTRY32>() as u32;

    if unsafe { Thread32First(snap, &mut entry) } != 0 {
        loop {
            if entry.th32OwnerProcessID == pid {
                unsafe {
                    let thread = OpenThread(THREAD_SUSPEND_RESUME, 0, entry.th32ThreadID);
                    if !thread.is_null() {
                        SuspendThread(thread);
                        CloseHandle(thread);
                    }
                }
            }
            if unsafe { Thread32Next(snap, &mut entry) } == 0 {
                break;
            }
        }
    }

    unsafe { CloseHandle(snap) };
}

fn resume_process_threads(pid: u32) {
    let snap = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) };
    if snap == INVALID_HANDLE_VALUE {
        return;
    }

    let mut entry: THREADENTRY32 = unsafe { zeroed() };
    entry.dwSize = std::mem::size_of::<THREADENTRY32>() as u32;

    if unsafe { Thread32First(snap, &mut entry) } != 0 {
        loop {
            if entry.th32OwnerProcessID == pid {
                unsafe {
                    let thread = OpenThread(THREAD_SUSPEND_RESUME, 0, entry.th32ThreadID);
                    if !thread.is_null() {
                        ResumeThread(thread);
                        CloseHandle(thread);
                    }
                }
            }
            if unsafe { Thread32Next(snap, &mut entry) } == 0 {
                break;
            }
        }
    }

    unsafe { CloseHandle(snap) };
}
