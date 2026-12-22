// codechi:test zit
//! Small Mach-O images with only the header, load command and signature fields read by the tracer.
use super::signature::{signature, Signature};
use std::fs::File;

fn inspect(bytes: &[u8]) -> Option<Signature> {
    let tmp = super::common::TempDir::new();
    let path = tmp.path("image");
    std::fs::write(&path, bytes).unwrap();
    let file = File::open(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    signature(&file, false)
}

const CPU: u32 = if cfg!(target_arch = "aarch64") { 0x0100000c } else { 0x01000007 };

fn header(cpu: u32, subtype: u32, commands: u32) -> Vec<u8> {
    [0xfeedfacf, cpu, subtype, 2, commands, 16 * commands, 0, 0].into_iter().flat_map(u32::to_le_bytes).collect()
}

fn universal(wide: bool) -> Vec<u8> {
    // Put the native slice second. Reading a 64-bit entry as 32 bits would seek to zero.
    let magic: u32 = if wide { 0xcafebabf } else { 0xcafebabe };
    let width = if wide { 32 } else { 20 };
    let mut bytes = vec![0; 128];
    bytes[..4].copy_from_slice(&magic.to_be_bytes());
    bytes[4..8].copy_from_slice(&2u32.to_be_bytes());
    bytes[8 + width..12 + width].copy_from_slice(&CPU.to_be_bytes());
    let offset = 8 + width + 8;
    bytes[offset + if wide { 7 } else { 3 }] = 128;
    bytes.extend(header(CPU, 0, 1));
    bytes.extend([0x1du32, 16, 48, 36].into_iter().flat_map(u32::to_le_bytes));
    bytes.extend([0xfade0cc0u32, 36, 1, 0, 20, 0xfade0c02, 16, 0, 0x10000].into_iter().flat_map(u32::to_be_bytes));
    bytes
}

#[test]
fn universal_32_bit_offsets_select_the_native_runtime() {
    assert_eq!(inspect(&universal(false)), Some(Signature::Hardened(None)));
}

#[test]
fn universal_64_bit_offsets_select_the_native_runtime() {
    assert_eq!(inspect(&universal(true)), Some(Signature::Hardened(None)));
}

#[test]
fn arm64e_with_capability_bits_is_unsupported() {
    assert_eq!(inspect(&header(0x0100000c, 0x80000002, 0)), None);
}

#[test]
fn a_script_has_no_mach_signature() {
    assert_eq!(inspect(b"#!/bin/sh\nexit 0\n"), None);
}

#[test]
fn no_code_signature_is_not_hardened() {
    assert_eq!(inspect(&header(CPU, 0, 0)), Some(Signature::Plain));
}
