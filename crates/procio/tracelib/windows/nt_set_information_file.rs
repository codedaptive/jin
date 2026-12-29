use crate::ffi::{GetLastError, Handle, Proc, SetLastError, STATUS_PROCEDURE_NOT_FOUND};
use crate::file_change::FileChange;
use crate::{handle_path::handle_path, patch::Patch, proc_address::proc_address, traced::traced, write_record::write_record};
use core::cell::Cell;
use core::ffi::c_void;
use core::mem::transmute;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

type NtSetInformationFile = unsafe extern "system" fn(Handle, *mut c_void, *mut c_void, u32, u32) -> i32;

static ORIGINAL: OnceLock<NtSetInformationFile> = OnceLock::new();

pub fn nt_set_information_file() -> Option<Patch> {
    let found = proc_address(true, c"NtSetInformationFile")?;
    ORIGINAL.set(unsafe { transmute::<Proc, NtSetInformationFile>(found) }).ok()?;
    Some(Patch { ntdll: true, name: c"NtSetInformationFile", hook: hook as *const () as usize })
}

unsafe extern "system" fn hook(file: Handle, io: *mut c_void, information: *mut c_void, length: u32, class: u32) -> i32 {
    let Some(original) = ORIGINAL.get().copied() else { return STATUS_PROCEDURE_NOT_FOUND };
    let call = || unsafe { original(file, io, information, length, class) };
    if !FileChange::tracks(class) {
        return call();
    }
    let source = Cell::new(None);
    traced(
        |outermost| {
            if outermost {
                let error = unsafe { GetLastError() };
                source.set(handle_path(file));
                unsafe { SetLastError(error) };
            }
            call()
        },
        |status| {
            let Some(from) = source.take() else { return };
            match unsafe { FileChange::decode(status, class, information, length) } {
                Some(FileChange::Remove) => write_record(&["remove", &from]),
                Some(FileChange::Rename { root, name }) => {
                    if let Some(to) = destination(&from, root, name) {
                        write_record(&["rename", &from, &to]);
                    }
                }
                None => {}
            }
        },
    )
}

fn destination(from: &str, root: Handle, name: String) -> Option<String> {
    let folder = if !root.is_null() {
        PathBuf::from(handle_path(root)?)
    } else if Path::new(&name).has_root() {
        return Some(name);
    } else {
        Path::new(from).parent()?.to_owned()
    };
    Some(folder.join(name).to_string_lossy().into_owned())
}
