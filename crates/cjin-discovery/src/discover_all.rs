use crate::listing_result::ListingResult;
use crate::list_roots::list_roots;
use cjin_cases::RunnerConfig;
use cjin_rows::Row;
use cjin_runner::Runner;
use cjin_store::Store;

pub fn discover_all<'a>(
    configs: &[RunnerConfig],
    select: &dyn Fn(&str) -> &'a dyn Runner,
    prebuild: &dyn Fn(&[String]),
    current: &dyn Fn(&Row) -> String,
    db: &(dyn Store + Sync),
) -> ListingResult {
    list_roots(configs, select, prebuild, current, &|_| true, false, db)
}
