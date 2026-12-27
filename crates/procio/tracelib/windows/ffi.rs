//! The kernel32 functions the library calls, the structures it reads (exact winternl.h and winnt.h layouts, the same
//! on x86_64 and aarch64) and the constants more than one file uses. One block of declarations, not one symbol per
//! file: they are the library's view of Win32, read together. `inject.rs` declares its own, identical where they
//! overlap, because procio compiles it too. No unit tests: the library runs only inside a Windows process; proved by
//! the Windows ZIT crates/procio/tests/trace_windows.rs.

use core::ffi::{c_char, c_void};

pub type Handle = *mut c_void;
/// FARPROC: what GetProcAddress returns, transmuted to the export's real type before it is called.
pub type Proc = unsafe extern "system" fn() -> isize;

pub const CREATE_SUSPENDED: u32 = 0x4;
pub const FILE_DIRECTORY_FILE: u32 = 0x1;
/// CreateOptions/OpenOptions FILE_OPEN_BY_FILE_ID: the object name is a file id, not a path.
pub const FILE_OPEN_BY_FILE_ID: u32 = 0x2000;
pub const GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS: u32 = 0x4;
pub const INVALID_HANDLE_VALUE: Handle = core::ptr::without_provenance_mut(usize::MAX);
/// What a hook returns if it runs before its original is known, which patching never allows.
pub const STATUS_PROCEDURE_NOT_FOUND: i32 = 0xC000_007A_u32 as i32;

/// UNICODE_STRING: `length` is in bytes, without a terminating NUL.
#[repr(C)]
pub struct UnicodeString {
    pub length: u16,
    pub _maximum_length: u16,
    pub buffer: *const u16,
}

/// OBJECT_ATTRIBUTES: the name a file call opens, relative to `root_directory` when that is set.
#[repr(C)]
pub struct ObjectAttributes {
    pub _length: u32,
    pub root_directory: Handle,
    pub object_name: *const UnicodeString,
    pub _attributes: u32,
    pub _security_descriptor: *mut c_void,
    pub _security_quality_of_service: *mut c_void,
}

/// PROCESS_INFORMATION.
#[repr(C)]
pub struct ProcessInformation {
    pub process: Handle,
    pub thread: Handle,
    pub process_id: u32,
    pub _thread_id: u32,
}

/// MEMORY_BASIC_INFORMATION (64-bit: PartitionId is present).
#[repr(C)]
pub struct MemoryBasicInformation {
    pub _base_address: *mut c_void,
    pub _allocation_base: *mut c_void,
    pub _allocation_protect: u32,
    pub _partition_id: u16,
    pub _region_size: usize,
    pub _state: u32,
    pub protect: u32,
    pub _kind: u32,
}

#[link(name = "kernel32")]
extern "system" {
    pub fn GetCurrentProcess() -> *mut c_void;
    pub fn GetCurrentProcessId() -> u32;
    pub fn GetCurrentThread() -> Handle;
    pub fn LocalFree(memory: Handle) -> Handle;
    pub fn GetModuleHandleW(name: *const u16) -> *mut c_void;
    pub fn GetModuleHandleExW(flags: u32, name: *const u16, module: *mut Handle) -> i32;
    pub fn GetModuleFileNameW(module: Handle, file_name: *mut u16, size: u32) -> u32;
    pub fn GetProcAddress(module: *mut c_void, name: *const c_char) -> Option<Proc>;
    pub fn FreeLibrary(module: Handle) -> i32;
    pub fn K32EnumProcessModules(process: Handle, modules: *mut Handle, bytes: u32, needed: *mut u32) -> i32;
    pub fn GetLastError() -> u32;
    pub fn SetLastError(code: u32);
    pub fn TlsAlloc() -> u32;
    pub fn TlsGetValue(index: u32) -> *mut c_void;
    pub fn TlsSetValue(index: u32, value: *mut c_void) -> i32;
    pub fn VirtualQuery(address: *const c_void, information: *mut MemoryBasicInformation, length: usize) -> usize;
    pub fn VirtualProtect(address: *mut c_void, size: usize, protect: u32, old: *mut u32) -> i32;
    pub fn GetCurrentDirectoryW(size: u32, buffer: *mut u16) -> u32;
    pub fn GetFileInformationByHandle(file: Handle, information: *mut [u32; 13]) -> i32;
    pub fn GetFinalPathNameByHandleW(file: Handle, path: *mut u16, length: u32, flags: u32) -> u32;
    pub fn CreateFileW(name: *const u16, access: u32, share: u32, security: *const c_void, disposition: u32,
        flags: u32, template: Handle) -> Handle;
    pub fn WriteFile(file: Handle, buffer: *const u8, bytes: u32, written: *mut u32, overlapped: *mut c_void) -> i32;
    pub fn QueryFullProcessImageNameW(process: Handle, flags: u32, name: *mut u16, size: *mut u32) -> i32;
    pub fn ResumeThread(thread: Handle) -> u32;
}
