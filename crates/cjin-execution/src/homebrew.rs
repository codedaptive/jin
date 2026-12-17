//! One list supplies both the links and the remedies for missing tools.
use super::executable;
use std::path::{Path, PathBuf};

pub const PREFIX: &str = "/opt/homebrew";
/// Remove links from earlier runs whose replacements take incompatible flags.
pub const RETIRED: &[&str] = &["time"];

/// Formula, executable in bin (empty for the plain names in gnubin), and names supplied.
/// Keep the names even on machines without the keg so a refusal can say what to install.
const TOOLS: &[(&str, &str, &str)] = &[
    ("bash", "bash", "sh bash"),
    ("git", "git", "git"),
    ("coreutils", "", "[ b2sum base32 base64 basename basenc cat chgrp chmod chown chroot cksum comm cp csplit cut
        date dd df dir dircolors dirname du echo env expand expr factor false fmt fold groups head hostid id install
        join link ln logname ls md5sum mkdir mkfifo mknod mktemp mv nice nl nohup nproc numfmt od paste pathchk
        pinky pr printenv printf ptx pwd readlink realpath rm rmdir seq sha1sum sha224sum sha256sum sha384sum
        sha512sum shred shuf sleep sort split stat stdbuf stty sum sync tac tail tee test timeout touch tr true
        truncate tsort tty uname unexpand uniq unlink users vdir wc who whoami yes"),
    ("sqlite", "sqlite3", "sqlite3"),
    ("llvm", "clang", "cc clang"),
    ("llvm", "clang++", "c++ clang++"),
    ("llvm", "llvm-nm", "nm"),
    ("gawk", "gawk", "awk"),
    ("grep", "ggrep", "grep"),
    ("findutils", "gfind", "find"),
    ("gnu-tar", "gtar", "tar"),
];

/// Find installed copies, including the programs of keg-only formulae.
pub fn links(prefix: &Path) -> impl Iterator<Item = (String, PathBuf)> + '_ {
    TOOLS.iter().flat_map(move |&(formula, binary, names)| {
        let keg = prefix.join("opt").join(formula);
        names.split_whitespace().filter_map(move |name| {
            let plain = keg.join("libexec/gnubin").join(name);
            let path = if binary.is_empty() {
                executable(&plain).then_some(plain)
            } else {
                [keg.join("bin").join(binary), plain, prefix.join("bin").join(binary)].into_iter().find(|p| executable(p))
            }?;
            Some((name.into(), path))
        })
    })
}

/// Only a protected system program can be replaced by a Homebrew tool of the same name.
pub(super) fn formula(entry: &str) -> Option<&'static str> {
    let path = Path::new(entry.strip_suffix(" (Protected)")?);
    if !matches!(path.parent()?.to_str()?, "/bin" | "/usr/bin") {
        return None;
    }
    let program = path.file_name()?;
    TOOLS.iter().find(|t| t.2.split_whitespace().any(|name| program == name)).map(|t| t.0)
}
