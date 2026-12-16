//! The two limits Jin keeps (ruling 52): one on a test's run and one on a build. Neither bounds an invocation; a
//! caller bounds that with `prove --within`.
use std::time::Duration;

/// A test file's run that passes this ends as an error for its tests, with feedback that they are slow.
pub const TEST_DEADLINE: Duration = Duration::from_secs(30);

/// A build that passes this ends as a failed build, whatever `--within` says.
pub const BUILD_DEADLINE: Duration = Duration::from_secs(6 * 60);
