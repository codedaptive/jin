use crate::linux::parse_stat_cpu::parse_stat_cpu;
use crate::machine_cpu::MachineCpu;

pub(crate) fn read_stat_cpu() -> Option<MachineCpu> {
    parse_stat_cpu(&std::fs::read_to_string("/proc/stat").ok()?)
}
