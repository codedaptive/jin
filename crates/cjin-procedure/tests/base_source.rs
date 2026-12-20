// codechi:test zit
mod stand_ins;

use cjin_procedure::BaseSource;
use stand_ins::Repo;

#[test]
fn prove_reports_the_source_in_the_size_and_default_base() {
    for (source, revision, plan, expected) in [
        (BaseSource::Given, "HEAD", false, None),
        (BaseSource::Upstream, "HEAD", false, None),
        (
            BaseSource::ForkPoint { commit: "abc1234".into() }, "abc1234", false,
            Some("no upstream: taken against the fork point from develop (abc1234); give --base <rev> to take another"),
        ),
        (BaseSource::Head, "HEAD", false, Some("no upstream and no develop: taken against HEAD; give --base <rev> to prove committed work")),
        (BaseSource::Head, "HEAD", true, Some("no upstream and no develop: taken against HEAD; give --base <rev> to prove committed work")),
    ] {
        let mut repo = Repo::new();
        repo.source = source.clone();
        repo.revision = revision.into();
        repo.edit("a/src.py", "2");
        let (report, result) = repo.prove("zut", Some("a"), plan, false);
        result.unwrap();
        let size = report.size.as_deref().unwrap();
        assert_eq!(report.default_base.as_deref(), expected, "{source:?}, plan={plan}");
        match expected {
            Some(sentence) => {
                assert_eq!(size.lines().count(), 2, "{source:?}, plan={plan}: {size}");
                assert_eq!(size.lines().last(), Some(sentence), "{source:?}, plan={plan}");
            }
            None => {
                assert_eq!(size.lines().count(), 1, "{source:?}: {size}");
                assert!(!size.contains("no upstream"), "{source:?}: {size}");
            }
        }
    }
}
