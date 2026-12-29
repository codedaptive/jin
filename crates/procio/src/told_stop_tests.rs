use super::ToldStop;

#[test]
fn term_goes_once_at_the_first_request_and_the_kill_waits_for_due() {
    let mut stop = ToldStop::default();
    let mut terms = 0;
    let rows = [(false, false, false, 0), (true, false, false, 1), (true, false, false, 1), (true, true, true, 1)];
    for (requested, due, expected, sent) in rows {
        assert_eq!(stop.step(requested, due, || terms += 1), expected, "{requested} {due}");
        assert_eq!(terms, sent, "{requested} {due}");
        assert_eq!(stop.sent(), sent == 1, "{requested} {due}");
    }
    let mut at_once = ToldStop::default();
    let mut terms = 0;
    assert!(at_once.step(true, true, || terms += 1));
    assert_eq!(terms, 0);
    assert!(!at_once.sent());
}
