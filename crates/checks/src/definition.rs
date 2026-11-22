//! The check's definition without a measure's numbers (spec s8, s20 item 3).

use crate::{definition_with_numbers, Check};

/// The check's definition in format 2 (see `definition_with_numbers`) with no numbers: a measure gets `numbers 0`.
/// A caller that has a measure's numbers (from `measure_numbers`) calls `definition_with_numbers` instead.
pub fn definition(check: &Check) -> Vec<u8> {
    definition_with_numbers(check, &[])
}
