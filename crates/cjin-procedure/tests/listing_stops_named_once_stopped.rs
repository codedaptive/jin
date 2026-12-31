// codechi:test zit
mod stand_ins;
use stand_ins::Repo;

#[test]
fn listing_stops_are_named_once_before_a_told_stop() {
    let mut repo = Repo::new();
    repo.roots = vec!["a".into(), "b".into(), "c".into()];
    repo.zones.push(("c".into(), vec!["c".into()]));
    repo.declared.push(("c/test_c.py".into(), "zut".into()));
    repo.reaches.insert("c/src.py".into(), vec!["c/test_c.py".into()]);
    repo.broken.extend(["1:py:a".into(), "1:py:b".into()]);
    repo.stopping.push("py:c".into());
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    repo.edit("c/src.py", "2");
    repo.edit("c/test_c.py", "1");
    let (report, proved) = repo.prove("zut", None, false, false);
    assert_eq!(stand_ins::failed(proved), "1:a does not compile");
    assert_eq!(*repo.listed.lock().unwrap(), ["py:a", "py:b", "py:c"]);
    assert_eq!(report.findings.iter().filter(|line| line.as_str() == "py:b: 1:b does not compile").count(), 1);
    assert_eq!(report.findings.iter().filter(|line| line.starts_with("py:a:")).count(), 0);
    assert_eq!(report.findings.iter().filter(|line| line.as_str() == "py:c: c listing was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.").count(), 1);
    assert_eq!(report.findings.iter().filter(|line| line.starts_with("py:c:")).count(), 1);
}
