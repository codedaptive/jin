use crate::trace::linux::aarch64_compat32::aarch64_compat32;

#[test]
fn aarch64_compat32_reads_the_arch_when_given_and_the_regset_length_otherwise() {
    let cases: [(&str, Option<u64>, usize, bool); 4] = [
        ("arch ARM", Some(0x4000_0028_u64 << 32), 272, true),
        ("info wins over length: arch AARCH64, 72 bytes", Some(0xC000_00B7_u64 << 32), 72, false),
        ("no info, 72-byte compat set", None, 72, true),
        ("no info, 272-byte user_pt_regs", None, 272, false),
    ];
    for (name, info, written, expected) in cases {
        assert_eq!(aarch64_compat32(info, written), expected, "{name}");
    }
}
