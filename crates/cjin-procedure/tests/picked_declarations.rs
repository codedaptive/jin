// codechi:test rit
mod stand_ins;
use stand_ins::{id, ran, Repo};

#[test]
fn picked_run_uses_the_header_when_ting_reports_another_level() {
    let mut repo = Repo::new();
    for files in [&mut repo.states, &mut repo.base] {
        let zut = files["a/test_one.py"].clone();
        let zit = files.insert("a/test_two.py".into(), zut).unwrap();
        files.insert("a/test_one.py".into(), zit);
    }
    repo.edit("a/src.py", "2");
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    result.unwrap();
    assert_eq!(report.wide, None);
    assert!(!repo.requested_blobs.lock().unwrap().contains(&repo.states["b/test_b.py"]));
    assert_eq!(ran(&report), [id("a/test_two.py")], "{}", report.text());
}
