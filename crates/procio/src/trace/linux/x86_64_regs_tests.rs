use crate::trace::linux::syscall_regs::SyscallRegs;
use crate::trace::linux::x86_64_regs::x86_64_regs;

#[test]
fn x86_64_regs_reads_orig_rax_and_the_six_argument_registers() {
    // Each word holds 100 plus its index in user_regs_struct, so every field is told apart: orig_rax is word 15;
    // rdi 14, rsi 13, rdx 12, r10 7, r8 9, r9 8.
    let words: [u64; 27] = std::array::from_fn(|index| 100 + index as u64);
    assert_eq!(x86_64_regs(&words), SyscallRegs { nr: 115, args: [114, 113, 112, 107, 109, 108] });
}
