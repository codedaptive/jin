// codechi:test zit
mod stand_ins;

use cjin_cases::Limits;
use stand_ins::Repo;
use std::time::Duration;

#[test]
fn prove_applies_configured_limits() {
    let mut repo = Repo::new();
    repo.limits = Some(Limits { test: Duration::from_secs(77), build: Duration::from_secs(780) });
    let (_, result) = repo.prove("zut", Some("a"), false, true);
    assert_eq!(cjin_runner::test_deadline(), Duration::from_secs(77), "prove result: {:?}", result.as_ref().map(|_| ()));
    assert_eq!(cjin_runner::build_limit(None), (Duration::from_secs(780), false));
}
