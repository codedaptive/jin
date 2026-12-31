use crate::ffi::{GetCurrentThread, Handle, LocalFree, Proc};
use crate::wide_cstr::wide_cstr;
use crate::NAMED_READS;

type GetThreadDescription = unsafe extern "system" fn(Handle, *mut *mut u16) -> i32;

pub fn thread_name() -> Option<String> {
    let address = *NAMED_READS.get()?;
    // SAFETY: start stores only GetThreadDescription, whose ABI is HRESULT (HANDLE, PWSTR*).
    let describe = unsafe { core::mem::transmute::<Proc, GetThreadDescription>(address) };
    let mut text = core::ptr::null_mut();
    // SAFETY: the current thread pseudo-handle is valid and text is a writable PWSTR slot.
    if unsafe { describe(GetCurrentThread(), &mut text) } < 0 {
        return None;
    }
    // SAFETY: on success the description is NUL-terminated and remains valid until LocalFree.
    let name = unsafe { wide_cstr(text) };
    // SAFETY: the returned allocation belongs to this caller and wide_cstr copied its contents.
    unsafe { LocalFree(text.cast()) };
    name.filter(|name| !name.is_empty() && !name.contains(['\t', '\r', '\n']))
}
