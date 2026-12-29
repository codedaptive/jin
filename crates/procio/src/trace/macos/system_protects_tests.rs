// codechi:test zut
use super::system_protects::system_protects;
use crate::{Unseen, UnseenWhy};
use std::fs::{self, OpenOptions};
use std::io::Write;

fn executable(flags: u32, platform: u8) -> Vec<u8> {
    let (cpu, subtype) = if cfg!(target_arch = "aarch64") { (0x0100000c, 0) } else { (0x01000007, 3) };
    let header = [0xfeedfacf, cpu, subtype, 2, 1, 16, 0, 0, 0x1d, 16, 48, 64];
    let signature = [0xfade0cc0, 64, 1, 0, 20, 0xfade0c02, 44, 0x20001, flags];
    let mut bytes: Vec<_> = header.into_iter().flat_map(u32::to_le_bytes).collect();
    bytes.extend(signature.into_iter().flat_map(u32::to_be_bytes));
    bytes.resize(112, 0);
    bytes[48 + 20 + 38] = platform;
    bytes
}

#[test]
fn a_copy_fault_is_protected_exactly_when_the_signature_keeps_the_tracer_out() {
    let plain = std::env::temp_dir().join(format!("jin-copy-fault-plain-{}", std::process::id()));
    let hardened = std::env::temp_dir().join(format!("jin-copy-fault-hardened-{}", std::process::id()));
    let reason = UnseenWhy::TracerCannotStart(Some("cannot start traced copy: Operation not permitted (os error 1)".into()));
    for (name, program, bytes, expected) in [
        ("system", "/bin/sh".into(), None, UnseenWhy::Protected),
        ("plain", plain, Some(executable(0, 0)), reason.clone()),
        ("hardened", hardened, Some(executable(0x10000, 0)), UnseenWhy::Protected),
    ] {
        if let Some(ref bytes) = bytes {
            OpenOptions::new().create_new(true).write(true).open(&program).unwrap().write_all(bytes).unwrap();
        }
        let input = vec![Unseen { program: program.clone(), why: reason.clone() }];
        let actual = super::protect_hardened::protect_hardened(input, system_protects);
        if bytes.is_some() {
            fs::remove_file(&program).unwrap();
        }
        assert_eq!(actual, [Unseen { program, why: expected }], "{name}");
    }
}

#[test]
fn a_program_under_usr_local_is_kept_out_only_when_its_signature_requires_it() {
    for (name, bytes, expected) in [
        ("hardened", executable(0x10000, 0), true),
        ("plain", executable(0, 0), false),
    ] {
        let path = std::env::temp_dir().join(format!("jin-usr-local-{name}-{}", std::process::id()));
        OpenOptions::new().create_new(true).write(true).open(&path).unwrap().write_all(&bytes).unwrap();
        let file = fs::File::open(&path).unwrap();
        let actual = super::system_protects::keeps_out::keeps_out(std::path::Path::new("/usr/local/bin/tool"), &file);
        drop(file);
        fs::remove_file(&path).unwrap();
        assert_eq!(actual, expected, "{name}");
    }
}

#[test]
fn runtime_or_library_validation_proves_protection() {
    let path = std::env::temp_dir().join(format!("jin-runtime-{}", std::process::id()));
    for (name, bytes, expected) in [
        ("runtime", executable(0x10000, 0), true),
        ("library validation", executable(0x2000, 0), true),
        ("plain", executable(0, 0), false),
        ("platform only", executable(0, 1), true),
        ("not Mach-O", b"text".to_vec(), false),
    ] {
        OpenOptions::new().create_new(true).write(true).open(&path).unwrap().write_all(&bytes).unwrap();
        let actual = system_protects(&path);
        fs::remove_file(&path).unwrap();
        assert_eq!(actual, expected, "{name}");
    }
    assert!(!system_protects(&path));
    for program in ["/bin/sh", "/usr/bin/true"] {
        assert!(system_protects(std::path::Path::new(program)), "{program}");
    }
}
