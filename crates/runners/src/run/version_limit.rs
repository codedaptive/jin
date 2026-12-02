//! `VERSION_LIMIT`: how long a version probe may run.
//!
//! No sibling unit tests: a constant holds no logic.

use std::time::Duration;

/// A version print takes well under a second; the limit stops a stuck toolchain proxy or any declared tool that
/// does not answer. 10 s leaves a slow first start room and still ends a stuck one soon.
pub(crate) const VERSION_LIMIT: Duration = Duration::from_secs(10);
