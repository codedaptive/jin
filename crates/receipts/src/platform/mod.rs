//! The platform a receipt was made on, the clock its start is read from, and what keeps a receipt from answering
//! here: the platform or a tool's version.

mod current_platform;
mod here;
mod millis_since_epoch;
mod mismatch;
mod mismatch_of;
mod now_ms;
mod platform_name;
mod unreadable_version;

pub use current_platform::current_platform;
pub use here::Here;
pub use mismatch::Mismatch;
pub use mismatch_of::mismatch_of;
pub use now_ms::now_ms;
pub use unreadable_version::UNREADABLE_VERSION;

#[cfg(test)]
mod current_platform_tests;
#[cfg(test)]
mod millis_since_epoch_tests;
#[cfg(test)]
mod mismatch_of_tests;
#[cfg(test)]
mod now_ms_tests;
#[cfg(test)]
mod platform_name_tests;
#[cfg(test)]
mod unreadable_version_tests;
