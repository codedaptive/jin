// codechi:test zut
use crate::{catch_up_error::CatchUpError, CliTing};
use cjin_ting::{NotReady, StopKind, TingError};
use std::time::{Duration, Instant};

#[test]
fn ends_a_question_in_the_window_or_its_own_bound() {
    let passed = Instant::now();
    let soon = passed + Duration::from_secs(300);
    let far = passed + Duration::from_secs(900);
    let bound = Duration::from_secs(600);
    let behind = || Err(CatchUpError::NotAsked);
    let cut = || Err(CatchUpError::Unchanged(TingError::NotReady(NotReady::Stopped(
        StopKind::Bound,
        "the call's --within bound passed; the same command asks again".into(),
        None,
    ))));
    let ting = |deadline| CliTing::new("ccting", "/r").with_question_bound(bound).with_deadline(deadline);
    for (name, deadline, window, until, expected) in [
        ("until passed", None, far, Some(passed), behind()),
        ("both passed at one moment", Some(passed), far, Some(passed), behind()),
        ("deadline passed before until", Some(passed), far, Some(soon), cut()),
        ("deadline passed, no until", Some(passed), far, None, cut()),
        ("window open", None, far, Some(soon), Ok(far)),
        ("window passed, until before the bound", None, passed, Some(soon), Ok(soon)),
    ] {
        assert_eq!(ting(deadline).ask_until(window, until), expected, "{name}");
    }
    for (name, until) in [("window passed, no until", None), ("window passed, until after the bound", Some(far))] {
        let end = ting(None).ask_until(passed, until).unwrap();
        assert!((passed + bound..=Instant::now() + bound).contains(&end), "{name}: {end:?}");
    }
}
