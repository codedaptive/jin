//! The platform a receipt was made on, the clock its start is read from, and whether a receipt was made here.

mod current_platform;
mod here;
mod made_here;
mod millis_since_epoch;
mod now_ms;
mod platform_name;

pub use current_platform::current_platform;
pub use here::Here;
pub(crate) use made_here::made_here;
pub use now_ms::now_ms;

#[cfg(test)]
mod current_platform_tests;
#[cfg(test)]
mod made_here_tests;
#[cfg(test)]
mod millis_since_epoch_tests;
#[cfg(test)]
mod now_ms_tests;
#[cfg(test)]
mod platform_name_tests;
