use crate::from_units::from_units;
use crate::units::{units, Unit};
use std::path::{Path, PathBuf};

pub fn plain(path: &Path) -> PathBuf {
    let named = units(path.as_os_str());
    let Some(bare) = after(&named, r"\\?\").or_else(|| after(&named, r"\??\")) else {
        return path.to_path_buf();
    };
    if starts_with_drive(bare) {
        return from_units(bare.to_vec());
    }
    match after(bare, r"UNC\") {
        Some(share) => from_units([&named[..1], &named[..1], share].concat()),
        None => path.to_path_buf(),
    }
}

fn after<'a>(units: &'a [Unit], lead: &str) -> Option<&'a [Unit]> {
    let rest = units.get(lead.len()..)?;
    units[..lead.len()]
        .iter()
        .map(|&unit| u32::from(unit))
        .eq(lead.bytes().map(u32::from))
        .then_some(rest)
}

fn starts_with_drive(units: &[Unit]) -> bool {
    units
        .first()
        .and_then(|&unit| char::from_u32(unit.into()))
        .is_some_and(|letter| letter.is_ascii_alphabetic())
        && after(&units[1..], r":\").is_some()
}

#[cfg(test)]
#[path = "plain_tests.rs"]
mod tests;
