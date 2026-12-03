//! `propose_check_file`: a `jin.toml` proposed for a repository's top, from the shapes found there.

use std::collections::BTreeMap;

use crate::{propose_check_file_with_also, CoverError, Proposal, RepoReader};

/// `propose_check_file_with_also` with no `also` paths: the same proposal, its checks without `also` lines.
pub fn propose_check_file(reader: &dyn RepoReader) -> Result<Proposal, CoverError> {
    propose_check_file_with_also(reader, &BTreeMap::new())
}
