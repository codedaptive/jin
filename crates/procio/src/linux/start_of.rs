use std::{fs, io};

use crate::linux::parse_btime::parse_btime;
use crate::linux::parse_start::parse_start;
use crate::start::Start;

const NANOS_PER_SECOND: u128 = 1_000_000_000;
const NANOS_PER_TICK: u128 = 10_000_000;

pub(crate) fn start_of(pid: u32) -> Start {
    let Some(booted) = fs::read_to_string("/proc/stat").ok().as_deref().and_then(parse_btime) else {
        return Start::Unknown;
    };
    let stat = match fs::read(format!("/proc/{pid}/stat")) {
        Ok(stat) => stat,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Start::Gone,
        Err(_) => return Start::Unknown,
    };
    match parse_start(&String::from_utf8_lossy(&stat)) {
        Some((true, _)) => Start::Gone,
        Some((false, ticks)) => {
            Start::At(u128::from(booted) * NANOS_PER_SECOND + u128::from(ticks) * NANOS_PER_TICK)
        }
        None => Start::Unknown,
    }
}
