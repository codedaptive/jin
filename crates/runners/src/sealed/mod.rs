//! The sealed run's copy (spec s8): every entry git sees, as read for the before hash, written out into a scratch
//! folder, run there and removed.

#[cfg(unix)]
mod copy_submodule;
mod sealed_copy;
mod sealed_copy_drop;
#[cfg(unix)]
mod sealed_git;
mod sealed_refusal;
#[cfg(unix)]
mod write_sealed_copy;
#[cfg(unix)]
mod write_submodule;

#[cfg(test)]
mod sealed_refusal_tests;

#[cfg(unix)]
pub(crate) use write_sealed_copy::write_sealed_copy;
