//! The PE image layouts the import-table patcher reads (winnt.h, PE32+: every module of a 64-bit process, x86_64
//! and aarch64 alike). One block of layouts, not one symbol per file: they nest, and are read together. Fields the
//! patcher does not read start with `_`. No unit tests: they describe images mapped in a Windows process; proved by
//! the Windows ZIT crates/procio/tests/trace_windows.rs.

/// IMAGE_DOS_HEADER: 64 bytes, `e_lfanew` at 0x3C.
#[repr(C)]
pub struct ImageDosHeader {
    pub e_magic: u16,
    pub _e_cblp: u16,
    pub _e_cp: u16,
    pub _e_crlc: u16,
    pub _e_cparhdr: u16,
    pub _e_minalloc: u16,
    pub _e_maxalloc: u16,
    pub _e_ss: u16,
    pub _e_sp: u16,
    pub _e_csum: u16,
    pub _e_ip: u16,
    pub _e_cs: u16,
    pub _e_lfarlc: u16,
    pub _e_ovno: u16,
    pub _e_res: [u16; 4],
    pub _e_oemid: u16,
    pub _e_oeminfo: u16,
    pub _e_res2: [u16; 10],
    pub e_lfanew: i32,
}

/// IMAGE_NT_HEADERS64: 264 bytes.
#[repr(C)]
pub struct ImageNtHeaders64 {
    pub signature: u32,
    pub _file_header: ImageFileHeader,
    pub optional_header: ImageOptionalHeader64,
}

/// IMAGE_FILE_HEADER: 20 bytes.
#[repr(C)]
pub struct ImageFileHeader {
    pub _machine: u16,
    pub _number_of_sections: u16,
    pub _time_date_stamp: u32,
    pub _pointer_to_symbol_table: u32,
    pub _number_of_symbols: u32,
    pub _size_of_optional_header: u16,
    pub _characteristics: u16,
}

/// IMAGE_OPTIONAL_HEADER64: 240 bytes, the data directories at 112.
#[repr(C)]
pub struct ImageOptionalHeader64 {
    pub magic: u16,
    pub _major_linker_version: u8,
    pub _minor_linker_version: u8,
    pub _size_of_code: u32,
    pub _size_of_initialized_data: u32,
    pub _size_of_uninitialized_data: u32,
    pub _address_of_entry_point: u32,
    pub _base_of_code: u32,
    pub _image_base: u64,
    pub _section_alignment: u32,
    pub _file_alignment: u32,
    pub _major_operating_system_version: u16,
    pub _minor_operating_system_version: u16,
    pub _major_image_version: u16,
    pub _minor_image_version: u16,
    pub _major_subsystem_version: u16,
    pub _minor_subsystem_version: u16,
    pub _win32_version_value: u32,
    pub _size_of_image: u32,
    pub _size_of_headers: u32,
    pub _check_sum: u32,
    pub _subsystem: u16,
    pub _dll_characteristics: u16,
    pub _size_of_stack_reserve: u64,
    pub _size_of_stack_commit: u64,
    pub _size_of_heap_reserve: u64,
    pub _size_of_heap_commit: u64,
    pub _loader_flags: u32,
    pub number_of_rva_and_sizes: u32,
    pub data_directory: [ImageDataDirectory; 16],
}

/// IMAGE_DATA_DIRECTORY.
#[repr(C)]
pub struct ImageDataDirectory {
    pub virtual_address: u32,
    pub _size: u32,
}

/// IMAGE_IMPORT_DESCRIPTOR: 20 bytes; the import directory is an array of them ended by a zeroed one.
#[repr(C)]
pub struct ImageImportDescriptor {
    /// The import name table's RVA (the union's OriginalFirstThunk); 0 in an image bound without one.
    pub original_first_thunk: u32,
    pub _time_date_stamp: u32,
    pub _forwarder_chain: u32,
    pub name: u32,
    /// The import address table's RVA: the slots the loader filled, parallel to the name table.
    pub first_thunk: u32,
}

/// IMAGE_THUNK_DATA64: an ordinal (top bit set) or the RVA of an IMAGE_IMPORT_BY_NAME (a u16 hint, then the
/// NUL-terminated name).
#[repr(C)]
pub struct ImageThunkData64 {
    pub u1: u64,
}
