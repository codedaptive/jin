use super::Decision;
use crate::cases::Listed;
use crate::scope::Scope;
use crate::{Ask, Proved, World};
use cjin_discovery::MissingStore;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) struct Run<'a> {
    pub missing: &'a MissingStore<'a>,
    pub world: &'a World<'a>,
    pub ask: &'a Ask,
    pub scope: Scope,
    pub left: BTreeMap<(String, String), BTreeSet<String>>,
    pub decided: BTreeMap<(String, String), Decision>,
    pub order: Vec<(String, String)>,
    pub listed: BTreeMap<String, Vec<Listed>>,
    pub unlisted: Vec<cjin_cases::TestCase>,
    pub prepared: BTreeMap<(String, String), crate::stored::Stored>,
    pub product: BTreeSet<String>,
    pub named: BTreeSet<String>,
    pub proved: Proved,
    pub wants: BTreeMap<(String, String), BTreeSet<String>>,
    pub failed: BTreeSet<String>,
    pub bounded: BTreeSet<String>,
    pub uncovered: BTreeSet<String>,
    pub ignored: BTreeSet<String>,
    pub unsettled: BTreeSet<String>,
    pub stored_failures: BTreeMap<String, cjin_report::Answer>,
    pub spared: BTreeMap<(String, String), Vec<(cjin_cases::TestCase, cjin_report::Answer)>>,
}
