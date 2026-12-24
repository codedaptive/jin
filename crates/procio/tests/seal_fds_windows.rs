// codechi:test zit
#![cfg(windows)]

use std::io::Read;
use std::os::windows::io::AsRawHandle;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;
use windows_sys::Win32::Foundation::{CloseHandle, SetHandleInformation, HANDLE_FLAG_INHERIT, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Console::{GetStdHandle, SetStdHandle, STD_OUTPUT_HANDLE};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};

fn ping_children(parent: u32) -> Vec<u32> {
    // SAFETY: The snapshot call takes a flag and an unused process ID.
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    assert_ne!(snapshot, INVALID_HANDLE_VALUE, "process snapshot failed");
    let mut entry = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
    let mut pings = Vec::new();
    // SAFETY: The snapshot is open and entry has the required size and writable storage.
    let mut more = unsafe { Process32FirstW(snapshot, &mut entry) };
    while more != 0 {
        if entry.th32ParentProcessID == parent {
            let len = entry.szExeFile.iter().position(|&unit| unit == 0).unwrap_or(entry.szExeFile.len());
            if String::from_utf16_lossy(&entry.szExeFile[..len]).eq_ignore_ascii_case("PING.EXE") {
                pings.push(entry.th32ProcessID);
            }
        }
        // SAFETY: The snapshot is open and entry remains valid writable storage.
        more = unsafe { Process32NextW(snapshot, &mut entry) };
    }
    // SAFETY: The snapshot is open, owned here, and not used after closing.
    unsafe { CloseHandle(snapshot) };
    pings
}

struct TreeGuard(procio::HeldTree);

impl Drop for TreeGuard {
    fn drop(&mut self) {
        self.0.end();
    }
}

#[test]
fn sealed_spawn_keeps_caller_stdout_from_a_detached_grandchild() {
    let (mut reader, writer) = std::io::pipe().unwrap();
    let handle = writer.as_raw_handle();
    // SAFETY: The writer owns a live handle throughout these calls.
    let prev = unsafe {
        assert_ne!(SetHandleInformation(handle, HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT), 0);
        let prev = GetStdHandle(STD_OUTPUT_HANDLE);
        assert!(!prev.is_null());
        assert_ne!(SetStdHandle(STD_OUTPUT_HANDLE, handle), 0);
        prev
    };

    let mut command = Command::new("cmd");
    command.args(["/d", "/c", "start /b ping -n 30 127.0.0.1 >NUL 2>NUL"])
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    procio::seal_fds(&mut command, true);
    let (mut child, tree) = procio::HeldTree::spawn(&mut command).unwrap();
    let _tree = TreeGuard(tree);
    let cmd_pid = child.id();
    let status = child.wait().unwrap();

    // SAFETY: The saved handle is restored before the pipe writer is dropped.
    assert_ne!(unsafe { SetStdHandle(STD_OUTPUT_HANDLE, prev) }, 0);
    drop(writer);
    assert!(status.success());

    let pings = ping_children(cmd_pid);
    assert_eq!(pings.len(), 1, "expected one ping grandchild, got {pings:?}");
    let grandchild = pings[0];

    let (send, recv) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = send.send(reader.read(&mut [0u8; 1]));
    });
    let result = recv.recv_timeout(Duration::from_secs(5));
    assert!(matches!(result, Ok(Ok(0))), "expected stdout pipe EOF within five seconds, got {result:?}");
    assert_eq!(ping_children(cmd_pid), vec![grandchild], "ping grandchild exited before EOF");
}
