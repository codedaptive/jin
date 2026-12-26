use crate::ffi::{GetFileInformationByHandle, Handle};

const FILE_ATTRIBUTE_DIRECTORY: u32 = 0x10;

pub fn handle_is_folder(handle: Handle) -> bool {
    let mut information = [0_u32; 13];
    // SAFETY: BY_HANDLE_FILE_INFORMATION is 13 u32 fields (52 bytes), which `information` holds.
    let found = unsafe { GetFileInformationByHandle(handle, &mut information) };
    found != 0 && information[0] & FILE_ATTRIBUTE_DIRECTORY != 0
}
