// codechi:test zut
use super::system_protects::system_protects;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

const CPU: u32 = if cfg!(target_arch = "aarch64") { 0x0100000c } else { 0x01000007 };

fn universal(wide: bool) -> Vec<u8> {
    let magic: u32 = if wide { 0xcafebabf } else { 0xcafebabe };
    let width = if wide { 32 } else { 20 };
    let mut bytes = vec![0; 128];
    bytes[..4].copy_from_slice(&magic.to_be_bytes());
    bytes[4..8].copy_from_slice(&2u32.to_be_bytes());
    bytes[8 + width..12 + width].copy_from_slice(&CPU.to_be_bytes());
    let offset = 8 + width + 8;
    bytes[offset + if wide { 7 } else { 3 }] = 128;
    bytes.extend(executable(0x10000, 0));
    bytes
}

fn executable(flags: u32, platform: u8) -> Vec<u8> {
    let subtype = if cfg!(target_arch = "aarch64") { 0 } else { 3 };
    let header = [0xfeedfacf, CPU, subtype, 2, 1, 16, 0, 0, 0x1d, 16, 48, 64];
    let signature = [0xfade0cc0, 64, 1, 0, 20, 0xfade0c02, 44, 0x20001, flags];
    let mut bytes: Vec<_> = header.into_iter().flat_map(u32::to_le_bytes).collect();
    bytes.extend(signature.into_iter().flat_map(u32::to_be_bytes));
    bytes.resize(112, 0);
    bytes[48 + 20 + 38] = platform;
    bytes
}

fn entitled(flags: u32, kind: u32, magic: u32, body: &[u8]) -> Vec<u8> {
    let mut bytes = executable(flags, 0);
    let blob_size = 8 + u32::try_from(body.len()).unwrap();
    let size = 72 + blob_size;
    bytes[44..48].copy_from_slice(&size.to_le_bytes());
    let index = [0xfade0cc0, size, 2, 0, 28, kind, 72];
    bytes.splice(48..68, index.into_iter().flat_map(u32::to_be_bytes));
    bytes.extend([magic, blob_size].into_iter().flat_map(u32::to_be_bytes));
    bytes.extend_from_slice(body);
    bytes
}

fn with_segment(name: &[u8]) -> Vec<u8> {
    let mut bytes = executable(0, 0);
    bytes[16..20].copy_from_slice(&2u32.to_le_bytes());
    bytes[20..24].copy_from_slice(&88u32.to_le_bytes());
    bytes[40..44].copy_from_slice(&120u32.to_le_bytes());
    let mut segment = [0; 72];
    segment[..4].copy_from_slice(&0x19u32.to_le_bytes());
    segment[4..8].copy_from_slice(&72u32.to_le_bytes());
    segment[8..8 + name.len()].copy_from_slice(name);
    bytes.splice(32..32, segment);
    bytes
}

#[test]
fn signature_proves_system_protection() {
    let path = std::env::temp_dir().join(format!("jin-runtime-{}", std::process::id()));
    enum Input {
        Written(Vec<u8>, u32),
        Existing(&'static str),
    }
    use Input::{Existing, Written};
    let allow = "com.apple.security.cs.allow-dyld-environment-variables";
    let disable = "com.apple.security.cs.disable-library-validation";
    let xml = |flags, entries: &[(&str, bool)]| {
        let mut plist = String::from(r#"<?xml version="1.0"?><plist version="1.0"><dict>"#);
        for (key, value) in entries {
            plist.push_str(&format!("<key>{key}</key><{value}/>"));
        }
        plist.push_str("</dict></plist>");
        Written(entitled(flags, 5, 0xfade7171, plist.as_bytes()), 0o755)
    };
    let mut failures = Vec::new();
    for (name, input, expected) in [
        ("32-bit native slice offset", Written(universal(false), 0o755), true),
        ("64-bit native slice offset", Written(universal(true), 0o755), true),
        ("script", Written(b"#!/bin/sh\nexit 0\n".to_vec(), 0o755), false),
        ("unsigned", Written([0xfeedfacf, CPU, 0, 2, 0, 0, 0, 0].into_iter().flat_map(u32::to_le_bytes).collect(), 0o755), false),
        ("runtime", Written(executable(0x10000, 0), 0o755), true),
        ("runtime + both true", xml(0x10000, &[(allow, true), (disable, true)]), false),
        ("runtime + allow-dyld only", xml(0x10000, &[(allow, true)]), true),
        ("runtime + disable-lv only", xml(0x10000, &[(disable, true)]), true),
        ("runtime + both false", xml(0x10000, &[(allow, false), (disable, false)]), true),
        ("library validation", Written(executable(0x2000, 0), 0o755), true),
        ("library validation + disable-lv", xml(0x2000, &[(disable, true)]), false),
        ("XML get-task-allow only", xml(0, &[("com.apple.security.get-task-allow", true)]), false),
        ("DER entitlements only", Written(entitled(0, 7, 0xfade7172, &[]), 0o755), false),
        ("setuid", Written(executable(0, 0), 0o4755), true),
        ("setgid", Written(executable(0, 0), 0o2755), true),
        ("__RESTRICT", Written(with_segment(b"__RESTRICT"), 0o755), true),
        ("__TEXT", Written(with_segment(b"__TEXT"), 0o755), false),
        ("plain", Written(executable(0, 0), 0o755), false),
        ("platform only", Written(executable(0, 1), 0o755), false),
        ("not Mach-O", Written(b"text".to_vec(), 0o755), false),
        ("SIP path", Existing("/bin/ls"), true),
    ] {
        let actual = match input {
            Existing(file) => system_protects(Path::new(file)),
            Written(bytes, mode) => {
                let mut file = OpenOptions::new().create_new(true).write(true).open(&path).unwrap();
                file.write_all(&bytes).unwrap();
                // SAFETY: getegid takes no arguments and only reads this process's credentials.
                let group = unsafe { libc::getegid() };
                std::os::unix::fs::fchown(&file, None, Some(group)).unwrap();
                file.set_permissions(fs::Permissions::from_mode(mode)).unwrap();
                let result = system_protects(&path);
                fs::remove_file(&path).unwrap();
                result
            }
        };
        if actual != expected {
            failures.push(format!("{name}: expected {expected}, got {actual}"));
        }
    }
    assert!(!system_protects(&path));
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
