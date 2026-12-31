use crate::Runners;
use cjin_cases::JinConfig;
use cjin_repo::Repository;
use std::path::Path;

pub struct PruneContext<'a> {
    pub top: &'a Path,
    pub config: &'a JinConfig,
    pub repo: &'a dyn Repository,
    pub runners: &'a dyn Runners,
}
