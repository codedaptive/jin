// codechi:test zit
mod stand_ins;
use stand_ins::{Question, Repo};

#[test]
fn a_plan_exits_0_for_what_it_cannot_know_and_5_for_a_stop() {
    for (name, stopped, expected) in [("told to stop", true, 5), ("not yet listed", false, 0)] {
        let mut repo = Repo::new();
        repo.listing_rows = true;
        repo.edit("a/src.py", "2");
        if stopped {
            repo.ting_fails = Some((Question::Fresh, cjin_ting::TingError::NotReady(
                cjin_ting::NotReady::Failed("index ended because Jin was told to stop".into()),
            )));
        }
        let (plan, result) = repo.prove("zut", Some("a"), true, false);
        result.unwrap_or_else(|e| panic!("{name}: {e} {}", plan.text()));
        if !stopped {
            assert!(plan.planned.iter().chain(&plan.findings).any(|line| line.contains("not yet known")), "{name}: {}", plan.text());
        }
        assert_eq!(plan.exit, expected, "{name}: {}", plan.text());
    }
}
