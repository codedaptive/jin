use crate::from_units::from_units;
use crate::units::{units, Unit};
use std::path::PathBuf;

pub(crate) fn joined(mut real: PathBuf, rest: &[Unit]) -> PathBuf {
    if rest.is_empty() {
        return real;
    }
    let lead = rest.iter().take_while(|&&unit| is_separator(unit)).count();
    if lead == 0 {
        real.push("");
    }
    let mut whole = units(real.as_os_str());
    let ended = whole.last().is_some_and(|&unit| is_separator(unit));
    whole.extend_from_slice(&rest[if ended { lead } else { 0 }..]);
    from_units(whole)
}

fn is_separator(unit: Unit) -> bool {
    char::from_u32(unit.into()).is_some_and(std::path::is_separator)
}
