use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

/// Writes `bin/cargo` (mode 0755): a sh script that appends one line `cargo <args>` to $TN_ACCEPT_MARK when its first
/// argument is `test`, then execs `real_cargo` with the same arguments. Put first on a child's PATH, it lets a case
/// count the test runs tn started without changing what they do.
pub fn install_cargo_shim(bin: &Path, real_cargo: &Path) {
    let real = real_cargo.to_string_lossy().replace('\'', r"'\''");
    let script = format!(
        "#!/bin/sh\n\
         # The acceptance cargo shim: logs each `cargo test` call, then runs the real cargo.\n\
         if [ \"$1\" = test ]; then printf '%s\\n' \"cargo $*\" >> \"$TN_ACCEPT_MARK\"; fi\n\
         exec '{real}' \"$@\"\n"
    );
    let shim = bin.join("cargo");
    fs::write(&shim, script).unwrap_or_else(|e| panic!("write {}: {e}", shim.display()));
    fs::set_permissions(&shim, fs::Permissions::from_mode(0o755))
        .unwrap_or_else(|e| panic!("chmod {}: {e}", shim.display()));
}
