use std::fs::File;
use std::os::unix::fs::FileExt;
use super::entitlements::entitlements;

const CPU: u32 = if cfg!(target_arch = "aarch64") { 0x0100000c } else { 0x01000007 };
const MH_MAGIC_64: u32 = 0xfeedfacf;
const LC_CODE_SIGNATURE: u32 = 0x1d;
const LC_SEGMENT_64: u32 = 0x19;
const CS_REQUIRE_LV: u32 = 0x2000;
const CS_RUNTIME: u32 = 0x10000;

type Signature = (bool, bool, bool, bool, Option<(bool, bool)>);
type Directory = (u32, Option<&'static str>, Option<Signature>, bool);

pub(super) fn code_directory(file: &File) -> Option<Directory> {
    let start = native_slice(file)?;
    let mut header = [0; 32];
    file.read_exact_at(&mut header, start).ok()?;
    let word = |i| little(&header, i);
    if word(0)? != MH_MAGIC_64 || word(4)? != CPU || word(12)? != 2 {
        return None;
    }
    let size = usize::try_from(word(20)?).ok()?;
    if size > 1024 * 1024 { return None; }
    let mut commands = vec![0; size];
    file.read_exact_at(&mut commands, start.checked_add(32)?).ok()?;
    let mut rest = commands.as_slice();
    let mut cause = None;
    let mut signed = None;
    let mut restricted = false;
    for _ in 0..word(16)? {
        let len = usize::try_from(little(rest, 4)?).ok()?;
        if len < 8 { return None; }
        let cmd = rest.get(..len)?;
        match little(cmd, 0)? & 0x7fff_ffff {
            LC_CODE_SIGNATURE => {
                let offset = start.checked_add(little(cmd, 8)?.into())?;
                signed = signature_flags(file, offset, little(cmd, 12)?);
            }
            LC_SEGMENT_64 => restricted |= cmd.get(8..24)?.split(|&b| b == 0).next()? == b"__RESTRICT",
            0xc | 0x18 | 0x1f | 0x20 | 0x23 | 0xe | 0x1c => {
                let path = cmd.get(usize::try_from(little(cmd, 8)?).ok()?..)?;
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
    Some((word(8)?, cause, signed, restricted))
}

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

fn signature_flags(file: &File, offset: u64, size: u32) -> Option<Signature> {
    let mut head = [0; 12];
    file.read_exact_at(&mut head, offset).ok()?;
    let len = big(&head, 4)?;
    let count = big(&head, 8)?;
    if big(&head, 0)? != 0xfade0cc0 || len > size || count > 128 || 12 + count * 8 > len {
        return None;
    }
    let mut directory = None;
    let mut blob = None;
    for i in 0..count {
        let mut slot = [0; 8];
        file.read_exact_at(&mut slot, offset.checked_add(12 + u64::from(i) * 8)?).ok()?;
        let kind = big(&slot, 0)?;
        let at = big(&slot, 4)?;
        match kind {
            0 => directory = Some(at),
            5 => blob = Some((kind, at)),
            7 if blob.is_none() => blob = Some((kind, at)),
            _ => {}
        }
    }
    let at = directory?;
    let mut header = [0; 16];
    if at.checked_add(16)? > len { return None; }
    file.read_exact_at(&mut header, offset.checked_add(at.into())?).ok()?;
    if big(&header, 0)? != 0xfade0c02 { return None; }
    let flags = big(&header, 12)?;
    let mut platform = [0];
    if big(&header, 4)? >= 39 {
        if at.checked_add(39)? > len { return None; }
        file.read_exact_at(&mut platform, offset.checked_add(u64::from(at) + 38)?).ok()?;
    }
    let grants = blob.map_or(Some((false, false)), |(kind, pos)| {
        read_grants(file, offset.checked_add(pos.into())?, len.checked_sub(pos)?, kind)
    });
    Some((flags & CS_RUNTIME != 0, blob.is_some(), platform[0] != 0, flags & CS_REQUIRE_LV != 0, grants))
}

fn read_grants(file: &File, offset: u64, available: u32, kind: u32) -> Option<(bool, bool)> {
    let mut head = [0; 8];
    if available < 8 { return None; }
    file.read_exact_at(&mut head, offset).ok()?;
    let magic = if kind == 5 { 0xfade7171 } else { 0xfade7172 };
    let size = big(&head, 4)?;
    if big(&head, 0)? != magic || size > available || size > 1024 * 1024 { return None; }
    let mut bytes = vec![0; usize::try_from(size.checked_sub(8)?).ok()?];
    file.read_exact_at(&mut bytes, offset.checked_add(8)?).ok()?;
    entitlements(kind, &bytes)
}

fn little(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

fn big(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}
