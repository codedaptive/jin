//! `write_slot`: writes one import address table slot. No unit tests: the library runs only inside a Windows
//! process; proved by the Windows ZIT crates/procio/tests/trace_windows.rs.

use crate::ffi::{MemoryBasicInformation, VirtualProtect, VirtualQuery};
use core::ptr::null_mut;

const PAGE_READWRITE: u32 = 0x04;
const PAGE_EXECUTE_READWRITE: u32 = 0x40;
/// PAGE_EXECUTE, PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE and PAGE_EXECUTE_WRITECOPY.
const EXECUTABLE: u32 = 0x10 | 0x20 | 0x40 | 0x80;

/// Puts `value` in `slot` unless it is there already. The page is made writable for the write and given back its
/// protection after; a page that also holds code (an import table merged into `.text`) stays executable meanwhile,
/// since another thread may be running it. The table's slots are pointer-aligned, so the store is one write: a
/// thread calling through the slot meanwhile gets the old address or the new one.
///
/// # Safety
/// `slot` is an import address table entry of a module that stays loaded during the call.
pub unsafe fn write_slot(slot: *mut usize, value: usize) {
    // SAFETY: the slot is mapped and readable (above).
    if unsafe { slot.read_unaligned() } == value {
        return;
    }
    let mut region = MemoryBasicInformation {
        _base_address: null_mut(),
        _allocation_base: null_mut(),
        _allocation_protect: 0,
        _partition_id: 0,
        _region_size: 0,
        _state: 0,
        protect: 0,
        _kind: 0,
    };
    let size = size_of::<MemoryBasicInformation>();
    // SAFETY: region is a MEMORY_BASIC_INFORMATION of the size given.
    if unsafe { VirtualQuery(slot.cast_const().cast(), &mut region, size) } == 0 {
        return;
    }
    let writable = if region.protect & EXECUTABLE == 0 { PAGE_READWRITE } else { PAGE_EXECUTE_READWRITE };
    let mut old = 0;
    // SAFETY: changes the protection of the slot's own page, given back below.
    if unsafe { VirtualProtect(slot.cast(), size_of::<usize>(), writable, &mut old) } == 0 {
        return;
    }
    // SAFETY: the page is writable now.
    unsafe { slot.write_unaligned(value) };
    let mut ignored = 0;
    // SAFETY: gives the page back the protection it had.
    unsafe { VirtualProtect(slot.cast(), size_of::<usize>(), old, &mut ignored) };
}
