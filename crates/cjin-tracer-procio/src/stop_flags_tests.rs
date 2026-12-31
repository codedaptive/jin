// codechi:test zut
use super::stop_flags::stop_flags;
use procio::Outcome;

#[test]
fn stop_flags_distinguish_refusal_from_interruption() {
    for (outcome, told, refused) in [
        (Outcome::Told, true, false),
        (Outcome::NotLaunched, true, true),
        (Outcome::Exited { code: 0 }, false, false),
        (Outcome::OverLimit, false, false),
        (Outcome::Hung, false, false),
    ] {
        assert_eq!(stop_flags(&outcome), (told, refused), "{outcome:?}");
    }
}
