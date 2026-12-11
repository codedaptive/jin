//! The scrub: what a shared receipt may hold (no outside path, host name, env value or secret).

mod host_name;
mod is_absolute;
mod is_long_mixed_run;
mod is_separator;
mod is_token_char;
mod looks_secret;
mod machine_label;
mod markers;
mod message_limit;
mod path_stops;
mod person_values;
mod remove_secrets;
mod replace_env_values;
mod scrub_context;
mod scrub_full_receipt;
mod scrub_message;
mod scrub_receipt;
mod scrub_test_name;
mod scrub_text;
mod secret_spans;
mod secret_token_start;
mod secret_value_start;
mod word_core;

pub use host_name::host_name;
use is_absolute::is_absolute;
use is_long_mixed_run::is_long_mixed_run;
use is_separator::is_separator;
use is_token_char::is_token_char;
pub use looks_secret::looks_secret;
pub use machine_label::machine_label;
use markers::{ENV, HOST, PATH};
pub use message_limit::MESSAGE_LIMIT;
use path_stops::PATH_STOPS;
use person_values::person_values;
pub use remove_secrets::remove_secrets;
use replace_env_values::replace_env_values;
pub use scrub_context::ScrubContext;
pub use scrub_full_receipt::scrub_full_receipt;
pub use scrub_message::scrub_message;
pub use scrub_receipt::scrub_receipt;
pub use scrub_test_name::scrub_test_name;
pub use scrub_text::scrub_text;
use secret_spans::secret_spans;
use secret_token_start::secret_token_start;
use secret_value_start::secret_value_start;
use word_core::word_core;

// Tests on real files, processes or the clock run in the integration group: their module name ends in
// `integration`, which the unit run skips (scripts/test_one.sh).
#[cfg(test)]
#[path = "host_name_tests.rs"]
mod host_name_integration;
#[cfg(test)]
#[path = "scrub_text_env_tests.rs"]
mod scrub_text_env_integration;
#[cfg(test)]
mod is_absolute_tests;
#[cfg(test)]
mod is_long_mixed_run_tests;
#[cfg(test)]
mod is_separator_tests;
#[cfg(test)]
mod is_token_char_tests;
#[cfg(test)]
mod looks_secret_tests;
#[cfg(test)]
mod machine_label_tests;
#[cfg(test)]
mod message_limit_tests;
#[cfg(test)]
mod person_values_tests;
#[cfg(test)]
mod remove_secrets_tests;
#[cfg(test)]
mod replace_env_values_tests;
#[cfg(test)]
mod scrub_context_tests;
#[cfg(test)]
mod scrub_full_receipt_tests;
#[cfg(test)]
mod scrub_message_tests;
#[cfg(test)]
mod scrub_receipt_tests;
#[cfg(test)]
mod scrub_test_name_tests;
#[cfg(test)]
mod scrub_text_tests;
#[cfg(test)]
mod secret_spans_tests;
#[cfg(test)]
mod secret_token_start_tests;
#[cfg(test)]
mod secret_value_start_tests;
#[cfg(test)]
mod word_core_tests;
