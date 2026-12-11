//! RunPlan: what one run of a check under its run locks needs beyond the store and the key.
//! No sibling test: it only declares a plain struct, which has no behaviour a test could fail on.
use checks::{Check, CheckIndex};
use receipts::{Narrowing, RunScope};
use runners::CoveredCode;
use std::collections::BTreeMap;
use std::path::Path;

pub(super) struct RunPlan<'a, 'f> {
    pub check: &'a Check,
    pub index: &'a CheckIndex<'f>,
    pub top: &'a Path,
    pub covered: CoveredCode,
    pub package: Option<Vec<String>>,
    pub names: Vec<String>,
    pub scope: RunScope,
    pub sealed: bool,
    pub last_list: Option<String>,
    pub settles: Vec<String>,
    pub live: bool,
    pub narrowing: &'a Narrowing,
    pub caller_env: BTreeMap<String, Option<String>>,
}
