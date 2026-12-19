use std::fs::File;

#[path = "code_directory.rs"]
mod code_directory;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Signature {
    Plain,
    Hardened(Option<&'static str>),
}

pub(super) fn signature(file: &File, system: bool) -> Option<Signature> {
    let (subtype, cause, signed) = code_directory::code_directory(file)?;
    let platform = signed.is_some_and(|(_, _, platform, _)| platform);
    if !system && !platform && cfg!(target_arch = "aarch64") && subtype & 0xffffff == 2 {
        return None;
    }
    Some(match signed {
        Some((runtime, true, ..)) if runtime || system || platform => Signature::Hardened(Some("code signature has entitlements")),
        Some((runtime, false, ..)) if runtime || platform => Signature::Hardened(cause),
        _ => Signature::Plain,
    })
}
