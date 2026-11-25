use std::fs;
use std::path::Path;

/// Writes the cargo shim into `bin`: a script that appends one line `cargo <args>` to $CCJIN_ACCEPT_MARK when its first
/// argument is `test`, then runs `real_cargo` with the same arguments and exits with its code. Put first on a child's
/// PATH, it lets a case count the test runs ccjin started without changing what they do.
///
/// On unix it is `bin/cargo`, a sh script with mode 0755. On Windows it is `bin/cargo.cmd`, a batch file: ccjin
/// resolves a bare `cargo` on PATH with PATHEXT, so the world's bin, first on PATH, gives it `cargo.cmd` before the
/// real `cargo.exe`. Its mark line ends in CRLF, as cmd's echo writes it.
pub fn install_cargo_shim(bin: &Path, real_cargo: &Path) {
    let (name, script) = shim(real_cargo);
    let shim = bin.join(name);
    fs::write(&shim, script).unwrap_or_else(|e| panic!("write {}: {e}", shim.display()));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&shim, fs::Permissions::from_mode(0o755))
            .unwrap_or_else(|e| panic!("chmod {}: {e}", shim.display()));
    }
}

/// The shim's file name and text on unix.
#[cfg(not(windows))]
fn shim(real_cargo: &Path) -> (&'static str, String) {
    let real = real_cargo.to_string_lossy().replace('\'', r"'\''");
    let script = format!(
        "#!/bin/sh\n\
         # The acceptance cargo shim: logs each `cargo test` call, then runs the real cargo.\n\
         if [ \"$1\" = test ]; then printf '%s\\n' \"cargo $*\" >> \"$CCJIN_ACCEPT_MARK\"; fi\n\
         exec '{real}' \"$@\"\n"
    );
    ("cargo", script)
}

/// The shim's file name and text on Windows. The echo is in parentheses with the redirection after them, so an
/// argument ending in a digit (`--test-threads 1`) is not read as a stream number. `%` in the real cargo's path is
/// doubled, as a batch file reads `%` as the start of a variable.
#[cfg(windows)]
fn shim(real_cargo: &Path) -> (&'static str, String) {
    let real = real_cargo.to_string_lossy().replace('%', "%%");
    let script = format!(
        "@echo off\r\n\
         rem The acceptance cargo shim: logs each `cargo test` call, then runs the real cargo.\r\n\
         if \"%~1\"==\"test\" (echo cargo %*)>>\"%CCJIN_ACCEPT_MARK%\"\r\n\
         \"{real}\" %*\r\n\
         exit /b %ERRORLEVEL%\r\n"
    );
    ("cargo.cmd", script)
}
