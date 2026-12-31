use core::ffi::c_void;
use core::mem::offset_of;
use core::ptr::addr_of;

const FILE_RENAME_INFORMATION: u32 = 10;
const FILE_DISPOSITION_INFORMATION: u32 = 13;
const FILE_DISPOSITION_INFORMATION_EX: u32 = 64;
const FILE_RENAME_INFORMATION_EX: u32 = 65;
const FILE_DISPOSITION_DELETE: u32 = 1;

#[repr(C)]
struct RenameInformation {
    _flags: u32,
    root: *mut c_void,
    name_bytes: u32,
    name: [u16; 1],
}

#[derive(Debug, PartialEq, Eq)]
pub enum FileChange {
    Remove,
    Rename { root: *mut c_void, name: String },
}

impl FileChange {
    pub fn tracks(class: u32) -> bool {
        matches!(class, FILE_DISPOSITION_INFORMATION | FILE_DISPOSITION_INFORMATION_EX
            | FILE_RENAME_INFORMATION | FILE_RENAME_INFORMATION_EX)
    }

    pub unsafe fn decode(status: i32, class: u32, information: *const c_void, length: u32) -> Option<Self> {
        if status != 0 || information.is_null() {
            return None;
        }
        let flags = match class {
            FILE_DISPOSITION_INFORMATION if length >= 1 => u32::from(unsafe { information.cast::<u8>().read() }),
            FILE_DISPOSITION_INFORMATION_EX if length >= 4 => unsafe { information.cast::<u32>().read_unaligned() },
            FILE_RENAME_INFORMATION | FILE_RENAME_INFORMATION_EX => return unsafe { rename(information, length as usize) },
            _ => return None,
        };
        (flags & FILE_DISPOSITION_DELETE != 0).then_some(Self::Remove)
    }
}

unsafe fn rename(information: *const c_void, length: usize) -> Option<FileChange> {
    const NAME: usize = offset_of!(RenameInformation, name);
    let available = length.checked_sub(NAME)?;
    let info = information.cast::<RenameInformation>();
    let bytes = unsafe { addr_of!((*info).name_bytes).read_unaligned() } as usize;
    if bytes == 0 || bytes > available || bytes % 2 != 0 {
        return None;
    }
    let root = unsafe { addr_of!((*info).root).read_unaligned() };
    let start = unsafe { information.byte_add(NAME).cast::<u16>() };
    let units = (0..bytes / 2).map(|i| unsafe { start.add(i).read_unaligned() });
    let name = char::decode_utf16(units).map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER)).collect();
    Some(FileChange::Rename { root, name })
}
