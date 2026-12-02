//! `inject`: loads Jin's tracing library into another process, perhaps still suspended (only ntdll and its image
//! mapped: the remote thread initialises the process before it runs LoadLibraryW, whose kernel32 sits at one
//! address in every process of a machine type until the next boot). Shared: procio's `trace::windows` and the
//! library both compile this file, so it names only core, std and `super::injection`, and declares its own Win32
//! functions. No unit tests: it acts on a live process; proved by the Windows ZIT crates/procio/tests/trace_windows.rs.

use super::injection::Injection;
use core::ffi::{c_char, c_void};
use core::ptr::{null, null_mut};

type Proc = unsafe extern "system" fn() -> isize;
type ThreadStart = unsafe extern "system" fn(*mut c_void) -> u32;

const MEM_COMMIT_AND_RESERVE: u32 = 0x1000 | 0x2000;
const MEM_RELEASE: u32 = 0x8000;
const PAGE_READWRITE: u32 = 0x04;
const WAIT_OBJECT_0: u32 = 0;
const WAIT_TIMEOUT: u32 = 0x102;
/// ProcessMachineTypeInfo (Windows 11): the machine a process runs as, which tells x64 emulated on ARM64 from native
/// ARM64. Older systems refuse it and IsWow64Process answers (before Windows 11 only WOW64 processes are foreign).
const PROCESS_MACHINE_TYPE_INFO: i32 = 9;

/// PROCESS_MACHINE_INFORMATION.
#[repr(C)]
struct ProcessMachineInformation { process_machine: u16, _reserved: u16, _attributes: u32 }

#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentProcess() -> *mut c_void;
    fn GetModuleHandleW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const c_char) -> Option<Proc>;
    fn GetLastError() -> u32;
    fn GetProcessInformation(process: *mut c_void, class: i32, information: *mut c_void, size: u32) -> i32;
    fn IsWow64Process(process: *mut c_void, wow64: *mut i32) -> i32;
    fn VirtualAllocEx(process: *mut c_void, address: *mut c_void, size: usize, kind: u32, protect: u32)
        -> *mut c_void;
    fn VirtualFreeEx(process: *mut c_void, address: *mut c_void, size: usize, kind: u32) -> i32;
    fn WriteProcessMemory(process: *mut c_void, address: *mut c_void, buffer: *const c_void, size: usize,
        written: *mut usize) -> i32;
    fn CreateRemoteThread(process: *mut c_void, security: *const c_void, stack: usize, start: ThreadStart,
        parameter: *mut c_void, flags: u32, thread_id: *mut u32) -> *mut c_void;
    fn WaitForSingleObject(handle: *mut c_void, milliseconds: u32) -> u32;
    fn GetExitCodeThread(thread: *mut c_void, code: *mut u32) -> i32;
    fn CloseHandle(handle: *mut c_void) -> i32;
}

/// Loads `library`, the NUL-terminated UTF-16 full path of the DLL, into `process` and waits up to `wait_ms` for
/// LoadLibraryW to return there. A process of another machine type is left untouched. On a timeout the thread and
/// the path's memory are left to the process (the thread may still read it); otherwise the memory is freed. Every
/// handle it opens is closed. The thread's exit code is the low 32 bits of the module handle, so a library placed
/// at a multiple of 4 GiB would read as `NotLoaded`.
///
/// # Safety
/// `process` is an open process handle with the rights CreateProcess grants (query, VM operation, VM write,
/// create thread); `library` ends with a NUL.
pub unsafe fn inject(process: *mut c_void, library: &[u16], wait_ms: u32) -> Injection {
    // SAFETY: the caller's process handle has query rights.
    match unsafe { same_machine(process) } {
        Some(true) => {}
        Some(false) => return Injection::OtherArchitecture,
        None => return failed(),
    }
    let Some(load_library) = load_library_w() else { return failed() };
    let size = core::mem::size_of_val(library);
    // SAFETY: a fresh read-write allocation in the caller's process, sized for the path.
    let remote = unsafe { VirtualAllocEx(process, null_mut(), size, MEM_COMMIT_AND_RESERVE, PAGE_READWRITE) };
    if remote.is_null() {
        return failed();
    }
    // SAFETY: remote holds `size` bytes; library is `size` bytes long.
    let written = unsafe { WriteProcessMemory(process, remote, library.as_ptr().cast(), size, null_mut()) };
    // SAFETY: load_library is LoadLibraryW's address, the same in the target (same machine type); remote holds the
    // NUL-terminated path.
    let start = || unsafe { CreateRemoteThread(process, null(), 0, load_library, remote, 0, null_mut()) };
    let thread = if written == 0 { null_mut() } else { start() };
    if thread.is_null() {
        let result = failed();
        // SAFETY: no thread was started, so nothing reads remote.
        unsafe { VirtualFreeEx(process, remote, 0, MEM_RELEASE) };
        return result;
    }
    // SAFETY: thread is the handle CreateRemoteThread returned.
    let result = match unsafe { WaitForSingleObject(thread, wait_ms) } {
        WAIT_OBJECT_0 => {
            let mut code = 0;
            // SAFETY: the thread has ended; code is a valid out pointer.
            let ended = unsafe { GetExitCodeThread(thread, &mut code) };
            let result = match (ended, code) {
                (0, _) => failed(),
                (_, 0) => Injection::NotLoaded,
                _ => Injection::Loaded,
            };
            // SAFETY: the thread has ended, so nothing reads remote any more.
            unsafe { VirtualFreeEx(process, remote, 0, MEM_RELEASE) };
            result
        }
        WAIT_TIMEOUT => Injection::TimedOut,
        _ => failed(),
    };
    // SAFETY: closes the handle CreateRemoteThread returned; the thread itself runs on if it has not ended.
    unsafe { CloseHandle(thread) };
    result
}

fn failed() -> Injection {
    // SAFETY: GetLastError has no preconditions.
    Injection::Failed(unsafe { GetLastError() })
}

/// LoadLibraryW's address in this process, called as a thread start: one pointer argument in, a pointer-sized result
/// of which the thread's exit code keeps the low 32 bits.
fn load_library_w() -> Option<ThreadStart> {
    let kernel32: Vec<u16> = "kernel32.dll".encode_utf16().chain([0]).collect();
    // SAFETY: kernel32 is NUL-terminated; kernel32.dll is loaded in every Win32 process.
    let module = unsafe { GetModuleHandleW(kernel32.as_ptr()) };
    if module.is_null() {
        return None;
    }
    // SAFETY: module is loaded; the name is NUL-terminated.
    let found = unsafe { GetProcAddress(module, c"LoadLibraryW".as_ptr()) }?;
    // SAFETY: LoadLibraryW(LPCWSTR) -> HMODULE has a thread start's shape at the machine level (above).
    Some(unsafe { core::mem::transmute::<Proc, ThreadStart>(found) })
}

/// Whether `process` runs as this process's machine type; None when neither question could be asked.
unsafe fn same_machine(process: *mut c_void) -> Option<bool> {
    // SAFETY: GetCurrentProcess has no preconditions.
    let own = unsafe { GetCurrentProcess() };
    // SAFETY: both are process handles with query rights.
    if let (Some(theirs), Some(ours)) = unsafe { (machine(process), machine(own)) } {
        return Some(theirs == ours);
    }
    // SAFETY: as above.
    unsafe { Some(wow64(process)? == wow64(own)?) }
}

unsafe fn machine(process: *mut c_void) -> Option<u16> {
    let mut information = ProcessMachineInformation { process_machine: 0, _reserved: 0, _attributes: 0 };
    let size = size_of::<ProcessMachineInformation>() as u32;
    // SAFETY: information is a PROCESS_MACHINE_INFORMATION of the size given.
    let ok = unsafe { GetProcessInformation(process, PROCESS_MACHINE_TYPE_INFO, (&raw mut information).cast(), size) };
    (ok != 0).then_some(information.process_machine)
}

unsafe fn wow64(process: *mut c_void) -> Option<bool> {
    let mut wow64 = 0;
    // SAFETY: wow64 is a valid BOOL out pointer.
    (unsafe { IsWow64Process(process, &mut wow64) } != 0).then_some(wow64 != 0)
}
