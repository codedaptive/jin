//! `VcsError` as a standard error.

use super::VcsError;

impl std::error::Error for VcsError {}
