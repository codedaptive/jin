use std::time::Duration;

#[test]
fn drain_pipes_says_whether_the_pipes_closed_within_the_grace() {
    for (closed, expected) in [(true, true), (false, false)] {
        let mut polls = 0;
        let drained = crate::drain_pipes(|| {
            polls += 1;
            closed
        }, Duration::ZERO);
        assert_eq!(drained, expected, "closed={closed}");
        assert_eq!(polls, 1, "closed={closed}");
    }
}
