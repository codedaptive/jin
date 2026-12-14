//! `substitute`: Jin's own copy of a program macOS will not let the tracer into.
//!
//! macOS's own programs (`/bin/sh`, `/bin/cp`, `/usr/bin/env` and the like) are protected: dyld loads no inserted
//! library into them, so what they read is never seen. With `JIN_TOOLS` naming a folder of traceable copies
//! (Homebrew builds), an exec of a protected program whose name has a copy there runs the copy instead, and so does a
//! script whose `#!` line names such a program. Other system executables and hardened tools get a signed copy on demand.

use std::ffi::{c_char, CStr, CString};
use std::io::Read;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::ptr;

use crate::config::Config;
use crate::under_protected_folder::under_protected_folder;

/// The program to run in place of the one asked for, and its arguments when they change (a script's interpreter
/// takes the script as an argument).
pub(crate) struct Substitute {
    pub(crate) path: CString,
    pub(crate) original: Option<CString>,
    pub(crate) failure: Option<String>,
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

/// The substitute for running `path` with `argv`, when there is one. Called from inside `quietly`.
pub(crate) fn substitute(config: &Config, path: *const c_char, argv: *const *const c_char) -> Option<Substitute> {
    let tools = config.tools.as_deref()?;
    if path.is_null() {
        return None;
    }
    // SAFETY: a non-null program path given to execve or posix_spawn is a NUL-terminated string, alive for the call.
    let asked = unsafe { CStr::from_ptr(path) }.to_bytes();
    if let Some(sub) = program(tools, asked) {
        return Some(sub);
    }
    let (interpreter, arg) = shebang(asked)?;
    let mut sub = program(tools, &interpreter)?;
    let first = if sub.original.is_some() { CString::new(interpreter).ok()? } else { sub.path.clone() };
    let mut new_argv = vec![first];
    if let Some(arg) = arg {
        new_argv.push(CString::new(arg).ok()?);
    }
    new_argv.push(CString::new(asked).ok()?);
    new_argv.extend(caller_args(argv).into_iter().skip(1));
    sub.argv = Some(new_argv);
    Some(sub)
}

/// Prefer the configured replacement for a protected name, including in a script.
fn program(tools: &Path, asked: &[u8]) -> Option<Substitute> {
    if under_protected_folder(Path::new(std::ffi::OsStr::from_bytes(asked))) {
        if let Some(path) = copy_of(tools, asked) {
            return Some(Substitute { original: None, failure: None, path, argv: None });
        }
    }
    crate::runtime::runtime(tools, asked)
}

/// `<tools>/<file name of program>`, when it exists.
fn copy_of(tools: &Path, program: &[u8]) -> Option<CString> {
    let name = program.rsplit(|b| *b == b'/').next().filter(|n| !n.is_empty())?;
    let copy = tools.join(std::ffi::OsStr::from_bytes(name));
    if !copy.is_file() || crate::runtime::is_link(tools, &copy) {
        return None;
    }
    CString::new(copy.as_os_str().as_bytes()).ok()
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
