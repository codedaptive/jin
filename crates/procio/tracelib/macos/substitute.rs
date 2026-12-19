use std::ffi::{c_char, CStr, CString};
use std::io::Read;
use std::os::unix::ffi::OsStrExt;
use std::ptr;

use crate::config::Config;
use crate::runtime::runtime;

pub(crate) struct Substitute {
    pub(crate) path: CString,
    pub(crate) original: Option<CString>,
    pub(crate) failure: Option<String>,
    pub(crate) untraced: bool,
    pub(crate) argv: Option<Vec<CString>>,
}

impl Substitute {
    /// The null-terminated argument array to pass: the new one, or the caller's.
    pub(crate) fn argv_ptrs(&self) -> Option<Vec<*const c_char>> {
        let argv = self.argv.as_ref()?;
        let mut ptrs: Vec<*const c_char> = argv.iter().map(|a| a.as_ptr()).collect();
        ptrs.push(ptr::null());
        Some(ptrs)
    }
}

pub(crate) fn substitute(config: &Config, path: *const c_char, argv: *const *const c_char) -> Option<Substitute> {
    config.tools.as_ref()?;
    if path.is_null() {
        return None;
    }
    // SAFETY: a non-null program path given to execve or posix_spawn is a NUL-terminated string, alive for the call.
    let asked = unsafe { CStr::from_ptr(path) }.to_bytes();
    if let Some(sub) = runtime(config, asked) {
        return Some(sub);
    }
    let (interpreter, arg) = shebang(asked)?;
    let mut sub = runtime(config, &interpreter)?;
    if sub.untraced {
        sub.path = CString::new(asked).ok()?;
        return Some(sub);
    }
    let mut new_argv = vec![CString::new(interpreter).ok()?];
    if let Some(arg) = arg {
        new_argv.push(CString::new(arg).ok()?);
    }
    new_argv.push(CString::new(asked).ok()?);
    new_argv.extend(caller_args(argv).into_iter().skip(1));
    sub.argv = Some(new_argv);
    Some(sub)
}

/// The interpreter of the script at `path` and its one optional argument, as macOS reads a `#!` line: the rest of
/// the line after the interpreter is one argument.
fn shebang(path: &[u8]) -> Option<(Vec<u8>, Option<Vec<u8>>)> {
    let mut file = std::fs::File::open(std::ffi::OsStr::from_bytes(path)).ok()?;
    let mut head = [0u8; 512];
    let n = file.read(&mut head).ok()?;
    let line = head.get(..n)?.strip_prefix(b"#!")?;
    let line = &line[..line.iter().position(|b| *b == b'\n')?];
    let line = trim(line);
    let split = line.iter().position(|b| *b == b' ' || *b == b'\t');
    let (interpreter, rest) = match split {
        Some(at) => (&line[..at], Some(trim(&line[at..]))),
        None => (line, None),
    };
    if interpreter.is_empty() {
        return None;
    }
    Some((interpreter.to_vec(), rest.filter(|r| !r.is_empty()).map(<[u8]>::to_vec)))
}

fn trim(bytes: &[u8]) -> &[u8] {
    let start = bytes.iter().position(|b| !b.is_ascii_whitespace()).unwrap_or(bytes.len());
    let end = bytes.iter().rposition(|b| !b.is_ascii_whitespace()).map_or(start, |e| e + 1);
    bytes.get(start..end).unwrap_or(&[])
}

/// The caller's arguments, copied.
fn caller_args(argv: *const *const c_char) -> Vec<CString> {
    let mut out = Vec::new();
    let mut at = argv;
    while !at.is_null() {
        // SAFETY: `argv` is a null-terminated array of NUL-terminated strings, as execve and posix_spawn require.
        let entry = unsafe { *at };
        if entry.is_null() {
            break;
        }
        // SAFETY: as above.
        out.push(unsafe { CStr::from_ptr(entry) }.to_owned());
        // SAFETY: `entry` was not the terminator, so the next element is in the array.
        at = unsafe { at.add(1) };
    }
    out
}
