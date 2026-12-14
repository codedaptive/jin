//! Read the native Mach-O code directory without starting a process or calling
//! Security.framework in a child between fork and exec.
use std::fs::File;
use std::os::unix::fs::FileExt;

const CPU: u32 = if cfg!(target_arch = "aarch64") { 0x0100000c } else { 0x01000007 };
const MH_MAGIC_64: u32 = 0xfeedfacf;
const LC_CODE_SIGNATURE: u32 = 0x1d;
const CS_RUNTIME: u32 = 0x10000;

/// The native executable slice must be traceable on this CPU. In particular,
/// arm64e (subtype 2, ignoring capability bits) cannot load Jin's arm64 library.
pub(super) fn hardened(file: &File) -> Option<bool> {
    let start = native_slice(file)?;
    let mut header = [0; 32];
    file.read_exact_at(&mut header, start).ok()?;
    let word = |i| little(&header, i);
    if word(0)? != MH_MAGIC_64
        || word(4)? != CPU
        || word(12)? != 2
        || (cfg!(target_arch = "aarch64") && word(8)? & 0xffffff == 2)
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
    for _ in 0..word(16)? {
        let len = little(rest, 4)? as usize;
        if len < 8 || len > rest.len() {
            return None;
        }
        if little(rest, 0)? == LC_CODE_SIGNATURE && len >= 16 {
            let offset = start.checked_add(little(rest, 8)?.into())?;
            return runtime_flag(file, offset, little(rest, 12)?);
        }
        rest = rest.get(len..)?;
    }
    Some(false)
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
fn runtime_flag(file: &File, offset: u64, size: u32) -> Option<bool> {
    let mut head = [0; 12];
    file.read_exact_at(&mut head, offset).ok()?;
    let len = big(&head, 4)?;
    if big(&head, 0)? != 0xfade0cc0 || len > size {
        return None;
    }
    for i in 0..big(&head, 8)?.min(128) {
        let mut slot = [0; 8];
        file.read_exact_at(&mut slot, offset.checked_add(12 + u64::from(i) * 8)?).ok()?;
        if big(&slot, 0)? == 0 {
            let at = big(&slot, 4)?;
            if at.checked_add(16)? > len {
                return None;
            }
            let mut directory = [0; 16];
            file.read_exact_at(&mut directory, offset.checked_add(at.into())?).ok()?;
            return (big(&directory, 0)? == 0xfade0c02).then_some(big(&directory, 12)? & CS_RUNTIME != 0);
        }
    }
    None
}

fn little(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

fn big(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}
