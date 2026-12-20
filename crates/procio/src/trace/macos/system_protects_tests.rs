// codechi:test zut
use super::system_protects::system_protects;
use std::fs::{self, OpenOptions};
use std::io::Write;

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

#[test]
fn runtime_or_library_validation_proves_protection() {
    let path = std::env::temp_dir().join(format!("jin-runtime-{}", std::process::id()));
    for (name, bytes, expected) in [
        ("32-bit native slice offset", universal(false), true),
        ("64-bit native slice offset", universal(true), true),
        ("script", b"#!/bin/sh\nexit 0\n".to_vec(), false),
        ("unsigned", [0xfeedfacf, CPU, 0, 2, 0, 0, 0, 0].into_iter().flat_map(u32::to_le_bytes).collect(), false),
        ("runtime", executable(0x10000, 0), true),
        ("library validation", executable(0x2000, 0), true),
        ("plain", executable(0, 0), false),
        ("platform only", executable(0, 1), false),
        ("not Mach-O", b"text".to_vec(), false),
    ] {
        OpenOptions::new().create_new(true).write(true).open(&path).unwrap().write_all(&bytes).unwrap();
        let actual = system_protects(&path);
        fs::remove_file(&path).unwrap();
        assert_eq!(actual, expected, "{name}");
    }
    assert!(!system_protects(&path));
}
