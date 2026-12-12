mod test_time;
mod test_times;
mod test_times_error;
mod test_times_error_display;
mod test_times_error_error;
mod test_times_error_from_io;
mod write_test_times;

pub use test_time::TestTime;
pub use test_times_error::TestTimesError;

#[cfg(test)]
mod test_time_tests;
#[cfg(test)]
mod test_times_error_display_tests;
#[cfg(test)]
mod test_times_error_error_tests;
#[cfg(test)]
mod test_times_error_from_io_tests;
#[cfg(test)]
#[path = "test_times_tests.rs"]
mod test_times_integration;
#[cfg(test)]
#[path = "write_test_times_tests.rs"]
mod write_test_times_integration;
