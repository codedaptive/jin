use crate::discover_picked;
use crate::Refused;
use cjin_cases::{RunnerConfig, TestCase};
use cjin_rows::Row;
use cjin_runner::Runner;
use cjin_store::Store;

pub fn discover_all<'a>(
    configs: &[RunnerConfig],
    select: &dyn Fn(&str) -> &'a dyn Runner,
    prebuild: &dyn Fn(&[String]),
    current: &dyn Fn(&Row) -> String,
    db: &(dyn Store + Sync),
) -> Result<(Vec<TestCase>, Vec<String>, Vec<String>, Refused), String> {
    discover_picked(configs, select, prebuild, current, db, &|_| false)
}
