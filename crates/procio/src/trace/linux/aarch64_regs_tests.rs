use crate::trace::linux::aarch64_regs::aarch64_regs;
use crate::trace::linux::syscall_regs::SyscallRegs;

#[test]
fn aarch64_regs_reads_x8_and_x0_to_x5() {
    // Each word holds 100 plus its index in user_pt_regs (x0..x30, sp, pc, pstate), so every field is told apart.
    let words: [u64; 34] = std::array::from_fn(|index| 100 + index as u64);
    assert_eq!(aarch64_regs(&words), SyscallRegs { nr: 108, args: [100, 101, 102, 103, 104, 105] });
}
