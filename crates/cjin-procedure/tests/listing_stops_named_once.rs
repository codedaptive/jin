// codechi:test zit
mod stand_ins;
use stand_ins::Repo;

#[test]
fn listing_stops_and_faults_are_named_once() {
    for name in ["two stops", "tagged then untagged fault"] {
        let mut repo = Repo::new();
        repo.roots = vec!["a".into(), "b".into()];
        repo.edit("a/src.py", "2");
        repo.edit("b/src.py", "2");
        match name {
            "two stops" => repo.broken.extend(["1:py:a".into(), "1:py:b".into()]),
            "tagged then untagged fault" => {
                repo.faulting.push("py:a".into());
                repo.untagged_faulting.push("py:b".into());
            }
            _ => unreachable!(),
        }
        let (report, proved) = repo.prove("zut", None, false, false);
        match name {
            "two stops" => {
                assert_eq!(*repo.listed.lock().unwrap(), ["py:a", "py:b", "rs:a"], "{name}");
                assert_eq!(proved.unwrap_err(), "1:a does not compile");
                assert_eq!(report.findings.iter().filter(|line| line.as_str() == "py:b: 1:b does not compile").count(), 1);
                assert_eq!(report.findings.iter().filter(|line| line.starts_with("py:a:")).count(), 0);
            }
            "tagged then untagged fault" => {
                assert_eq!(*repo.listed.lock().unwrap(), ["py:a", "py:b"], "{name}");
                assert!(proved.is_ok(), "{proved:?}");
                assert_eq!(report.exit, 4);
                assert_eq!(report.faults.iter().map(|fault| fault.reason.as_str()).collect::<Vec<_>>(), ["listing-timeout", "tool-missing"]);
                assert_eq!(report.refusal.as_deref(), Some(concat!(
                    "py:a: a listing was stopped at the 360 s deadline, with every process it started.\n",
                    "tool fault: listing-timeout; slower path: a longer [limits] build\n",
                    "py:b: b tool is missing\n",
                    "tool fault: tool-missing; slower path: install it",
                )));
            }
            _ => unreachable!(),
        }
    }
}
