// codechi:test zit
mod stand_ins;

use cjin_cases::Limits;
use stand_ins::Repo;
use std::time::Duration;

#[test]
fn proven_applies_configured_limits() {
    let mut repo = Repo::new();
    repo.limits = Some(Limits { test: Duration::from_secs(91), build: Duration::from_secs(840) });
    let (_, result) = repo.proven("zut", None);
    assert_eq!(cjin_runner::test_deadline(), Duration::from_secs(91), "proven result: {:?}", result);
    assert_eq!(cjin_runner::build_limit(None), (Duration::from_secs(840), false));
}
