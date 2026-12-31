// codechi:test zit
mod stand_ins;

use stand_ins::Repo;

#[test]
fn told_line_counts_two_runs_ended_during_the_call() {
    let mut repo = Repo::new();
    repo.roots = vec!["a".into(), "b".into()];
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    repo.stopping.push("py:a".into());
    repo.stop_on_listing = true;
    repo.other_ends_at_listing.push("cargo listing build");
    let (report, proved, result) = repo.prove_carried("zut", None, false, true);
    let text = report.text();
    assert_eq!(proved.launched, 0, "{result:?}: {text}");
    assert!(text.contains("Jin was told to stop; it ended 2 runs and launched nothing more."), "{result:?}: {text}");
}
