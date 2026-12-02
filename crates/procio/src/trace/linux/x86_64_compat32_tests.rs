use crate::trace::linux::x86_64_compat32::x86_64_compat32;

#[test]
fn x86_64_compat32_reads_the_arch_when_given_and_cs_otherwise() {
    let regs_with_cs = |cs: u64| -> [u64; 27] {
        let mut words = [0u64; 27];
        words[17] = cs;
        words
    };
    let cases: [(&str, Option<u64>, u64, bool); 4] = [
        ("int 0x80 from 64-bit code: arch I386, cs 0x33", Some((0x4000_0003_u64 << 32) | 1), 0x33, true),
        ("info wins over cs: arch X86_64, cs 0x23", Some(0xC000_003E_u64 << 32), 0x23, false),
        ("no info, 32-bit cs 0x23", None, 0x23, true),
        ("no info, 64-bit cs 0x33", None, 0x33, false),
    ];
    for (name, info, cs, expected) in cases {
        assert_eq!(x86_64_compat32(info, &regs_with_cs(cs)), expected, "{name}");
    }
}
