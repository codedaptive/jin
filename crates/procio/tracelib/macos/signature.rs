//! Read the native Mach-O code directory without starting a process or calling
//! Security.framework in a child between fork and exec.
use std::fs::File;
use std::os::unix::fs::FileExt;

const CPU: u32 = if cfg!(target_arch = "aarch64") { 0x0100000c } else { 0x01000007 };
const MH_MAGIC_64: u32 = 0xfeedfacf;
const LC_CODE_SIGNATURE: u32 = 0x1d;
const CS_RUNTIME: u32 = 0x10000;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Signature {
    Plain,
    /// A reason the signed program cannot safely move, if any.
    Hardened(Option<&'static str>),
}

/// Inspect the native slice, including arm64e for system programs and their copies.
pub(super) fn signature(file: &File, system: bool) -> Option<Signature> {
    let start = native_slice(file)?;
    let mut header = [0; 32];
    file.read_exact_at(&mut header, start).ok()?;
    let word = |i| little(&header, i);
    if word(0)? != MH_MAGIC_64
        || word(4)? != CPU
        || word(12)? != 2
    {
        return None;
    }
    let size = word(20)? as usize;
    if size > 1024 * 1024 {
        return None;
    }
    let mut commands = vec![0; size];
    file.read_exact_at(&mut commands, start.checked_add(32)?).ok()?;
    let mut rest = commands.as_slice();
    let mut cause = None;
    let mut signed = None;
    for _ in 0..word(16)? {
        let len = little(rest, 4)? as usize;
        if len < 8 || len > rest.len() {
            return None;
        }
        let cmd = rest.get(..len)?;
        match little(cmd, 0)? & 0x7fff_ffff {
            LC_CODE_SIGNATURE => {
                let offset = start.checked_add(little(cmd, 8)?.into())?;
                signed = Some(runtime_flag(file, offset, little(cmd, 12)?)?);
            }
            // Dylib loads (ordinary, weak, re-export, lazy, upward), dyld and rpaths.
            0xc | 0x18 | 0x1f | 0x20 | 0x23 | 0xe | 0x1c => {
                let path = cmd.get(little(cmd, 8)? as usize..)?;
                if path.starts_with(b"@executable_path") {
                    cause = Some("load command uses @executable_path");
                } else if path.starts_with(b"@loader_path") {
                    cause = Some("load command uses @loader_path");
                }
            }
            _ => {}
        }
        rest = rest.get(len..)?;
    }
    // A test can copy a platform executable out of /bin. Its signature still keeps dyld
    // from loading the tracer, even though the new name is an ordinary temporary file.
    let platform = signed.is_some_and(|(_, _, platform)| platform);
    if !system && !platform && cfg!(target_arch = "aarch64") && word(8)? & 0xffffff == 2 {
        return None;
    }
    Some(match signed {
        Some((runtime, true, _)) if runtime || system || platform => Signature::Hardened(Some("code signature has entitlements")),
        Some((runtime, false, _)) if runtime || platform => Signature::Hardened(cause),
        _ => Signature::Plain,
    })
}

/// Universal binaries have a big-endian table of 32- or 64-bit file offsets.
fn native_slice(file: &File) -> Option<u64> {
    let mut head = [0; 8];
    file.read_exact_at(&mut head, 0).ok()?;
    let width = match big(&head, 0)? {
        0xcafebabe => 20,
        0xcafebabf => 32,
        _ => return Some(0),
    };
    for i in 0..big(&head, 4)?.min(64) {
        let mut arch = [0; 16];
        file.read_exact_at(&mut arch, 8 + u64::from(i) * width).ok()?;
        if big(&arch, 0)? == CPU {
            return if width == 20 {
                Some(big(&arch, 8)?.into())
            } else {
                Some(u64::from_be_bytes(arch[8..].try_into().ok()?))
            };
        }
    }
    None
}

/// Slot zero of the embedded signature is the primary CodeDirectory. Its
/// flags are the ones printed by codesign -d, including ad hoc signatures.
fn runtime_flag(file: &File, offset: u64, size: u32) -> Option<(bool, bool, bool)> {
    let mut head = [0; 12];
    file.read_exact_at(&mut head, offset).ok()?;
    let len = big(&head, 4)?;
    if big(&head, 0)? != 0xfade0cc0 || len > size {
        return None;
    }
    let count = big(&head, 8)?;
    if count > 128 || 12 + count * 8 > len {
        return None;
    }
    let mut runtime = None;
    let mut entitled = false;
    let mut platform = false;
    for i in 0..count {
        let mut slot = [0; 8];
        file.read_exact_at(&mut slot, offset.checked_add(12 + u64::from(i) * 8)?).ok()?;
        let kind = big(&slot, 0)?;
        entitled |= matches!(kind, 5 | 7); // XML and DER entitlement slots.
        if kind == 0 {
            let at = big(&slot, 4)?;
            if at.checked_add(16)? > len {
                return None;
            }
            let mut directory = [0; 16];
            file.read_exact_at(&mut directory, offset.checked_add(at.into())?).ok()?;
            // The CodeDirectory platform byte is zero for a non-platform binary.
            if big(&directory, 4)? >= 39 {
                if at.checked_add(39)? > len {
                    return None;
                }
                let mut byte = [0];
                file.read_exact_at(&mut byte, offset.checked_add(u64::from(at) + 38)?).ok()?;
                platform = byte[0] != 0;
            }
            runtime = (big(&directory, 0)? == 0xfade0c02).then_some(big(&directory, 12)? & CS_RUNTIME != 0);
        }
    }
    Some((runtime?, entitled, platform))
}

fn little(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

fn big(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}
