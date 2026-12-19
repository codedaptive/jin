// codechi:test rit
mod stand_ins;
use stand_ins::{ran, Repo};

const LIVE: &str = "py:a/test_one.py::test_one";

#[test]
fn uncertain_reach_spares_only_a_pass_with_unrelated_reads() {
    for (name, reads, rerun) in [
        ("unrelated", vec!["a/test_three.py".into()], false),
        ("own file", vec!["a/test_one.py".into()], true),
    ] {
        let mut repo = Repo::new();
        repo.listing_rows = true;
        repo.uncertain.push("a/test_one.py".into());
        repo.reads.insert(LIVE.into(), reads);
        let (first, result) = repo.prove("zut", Some("a"), false, true);
        result.unwrap();
        assert!(ran(&first).contains(&LIVE.into()), "{name}: {}", first.text());
        repo.edit("a/src.py", "2");
        let (next, result) = repo.prove("zut", Some("a"), false, false);
        result.unwrap();
        assert_eq!(ran(&next).contains(&LIVE.into()), rerun, "{name}: {}", next.text());
        println!("{name}: passed");
    }
}
