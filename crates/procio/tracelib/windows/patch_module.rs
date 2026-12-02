//! `patch_module`: replaces the hooked imports in one module's import address table. No unit tests: the library
//! runs only inside a Windows process; proved by the Windows ZIT crates/procio/tests/trace_windows.rs.

use crate::patch::Patch;
use crate::pe::{ImageDosHeader, ImageImportDescriptor, ImageNtHeaders64, ImageThunkData64};
use crate::write_slot::write_slot;
use core::ffi::CStr;

const IMAGE_DOS_SIGNATURE: u16 = 0x5A4D;
const IMAGE_NT_SIGNATURE: u32 = 0x4550;
const PE32_PLUS: u16 = 0x20B;
const IMPORT_DIRECTORY: usize = 1;
const ORDINAL_FLAG: u64 = 1 << 63;
const NAME_RVA: u64 = 0x7FFF_FFFF;

/// Each import named in its name table that one of `patches` names, from a matching DLL, gets the hook's address.
/// Imports by ordinal, and descriptors without a name table (images bound without one), are left as they are.
///
/// # Safety
/// `base` is the base of a PE32+ image the loader mapped, which stays loaded during the call.
pub unsafe fn patch_module(base: *const u8, patches: &[Patch]) {
    // SAFETY: a mapped image starts with its DOS header.
    let dos = unsafe { base.cast::<ImageDosHeader>().read_unaligned() };
    if dos.e_magic != IMAGE_DOS_SIGNATURE {
        return;
    }
    // SAFETY: e_lfanew is the NT headers' offset in the image.
    let nt = unsafe { base.wrapping_offset(dos.e_lfanew as isize).cast::<ImageNtHeaders64>().read_unaligned() };
    let optional = &nt.optional_header;
    if nt.signature != IMAGE_NT_SIGNATURE
        || optional.magic != PE32_PLUS
        || optional.number_of_rva_and_sizes as usize <= IMPORT_DIRECTORY
    {
        return;
    }
    let imports = optional.data_directory[IMPORT_DIRECTORY].virtual_address as usize;
    if imports == 0 {
        return;
    }
    let mut descriptor = base.wrapping_add(imports).cast::<ImageImportDescriptor>();
    loop {
        // SAFETY: the import directory is an array of descriptors ended by a zeroed one.
        let entry = unsafe { descriptor.read_unaligned() };
        if entry.name == 0 {
            return;
        }
        // SAFETY: one of this image's descriptors.
        unsafe { patch_descriptor(base, &entry, patches) };
        descriptor = descriptor.wrapping_add(1);
    }
}

/// Only imports from ntdll, kernel32, kernelbase and the api-ms-win sets that forward to them are replaced, so a
/// function of the same name from another DLL is left alone.
unsafe fn patch_descriptor(base: *const u8, entry: &ImageImportDescriptor, patches: &[Patch]) {
    if entry.original_first_thunk == 0 {
        return;
    }
    // SAFETY: name is the RVA of the imported DLL's NUL-terminated name.
    let dll = unsafe { CStr::from_ptr(base.wrapping_add(entry.name as usize).cast()) }.to_bytes();
    let ntdll = dll.eq_ignore_ascii_case(b"ntdll.dll");
    let kernel = dll.eq_ignore_ascii_case(b"kernel32.dll")
        || dll.eq_ignore_ascii_case(b"kernelbase.dll")
        || dll.get(..11).is_some_and(|prefix| prefix.eq_ignore_ascii_case(b"api-ms-win-"));
    if !ntdll && !kernel {
        return;
    }
    let names = base.wrapping_add(entry.original_first_thunk as usize).cast::<ImageThunkData64>();
    let slots = base.wrapping_add(entry.first_thunk as usize).cast::<usize>().cast_mut();
    let mut index = 0;
    loop {
        // SAFETY: the name table is an array of thunks ended by a zero one.
        let thunk = unsafe { names.wrapping_add(index).read_unaligned() }.u1;
        if thunk == 0 {
            return;
        }
        if thunk & ORDINAL_FLAG == 0 {
            // SAFETY: a name thunk holds the RVA of an IMAGE_IMPORT_BY_NAME: a u16 hint, then the name.
            let name = unsafe { CStr::from_ptr(base.wrapping_add((thunk & NAME_RVA) as usize + 2).cast()) };
            if let Some(patch) = patches.iter().find(|patch| patch.ntdll == ntdll && patch.name == name) {
                // SAFETY: the address table runs parallel to the name table, so this is the import's slot.
                unsafe { write_slot(slots.wrapping_add(index), patch.hook) };
            }
        }
        index += 1;
    }
}
