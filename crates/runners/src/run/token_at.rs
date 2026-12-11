use std::path::Path;

use super::RunToken;

#[derive(Debug, Clone, Copy)]
pub(crate) enum TokenAt<'a> {
    Store,
    In(&'a Path),
    Given(&'a RunToken),
}
