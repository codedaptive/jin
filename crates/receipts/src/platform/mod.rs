//! The platform a receipt was made on and the clock its start is read from.

mod current_platform;
mod millis_since_epoch;
mod now_ms;
mod platform_name;

pub use current_platform::current_platform;
pub use now_ms::now_ms;

#[cfg(test)]
mod current_platform_tests;
#[cfg(test)]
mod millis_since_epoch_tests;
#[cfg(test)]
mod now_ms_tests;
#[cfg(test)]
mod platform_name_tests;
