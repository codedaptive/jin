use super::fixture_receipt::fixture_receipt;
use super::{normalise_times, DurationWord, Durations};

#[test]
fn the_numbers_follow_the_words() {
    use DurationWord::{InvalidOrder, Measured as M, NotApplicable, NotObserved, Pending};
    // The fixture's wall is 1.5 and its CPU 0.25. Each row: words, build seconds before, then the words, wall, CPU and
    // build seconds after.
    type Row = (&'static str, Option<Durations>, Option<f64>, Option<Durations>, f64, f64, Option<f64>);
    let rows: [Row; 8] = [
        ("old receipt unchanged", None, Some(3.0), None, 1.5, 0.25, Some(3.0)),
        ("all measured unchanged", Some(Durations { wall: M, cpu: M, build: M }), Some(3.0), Some(Durations { wall: M, cpu: M, build: M }), 1.5, 0.25, Some(3.0)),
        ("wall pending zeroed", Some(Durations { wall: Pending, cpu: M, build: M }), Some(3.0), Some(Durations { wall: Pending, cpu: M, build: M }), 0.0, 0.25, Some(3.0)),
        ("cpu not applicable zeroed", Some(Durations { wall: M, cpu: NotApplicable, build: M }), Some(3.0), Some(Durations { wall: M, cpu: NotApplicable, build: M }), 1.5, 0.0, Some(3.0)),
        ("build not observed loses seconds", Some(Durations { wall: M, cpu: M, build: NotObserved }), Some(3.0), Some(Durations { wall: M, cpu: M, build: NotObserved }), 1.5, 0.25, None),
        ("build invalid order loses seconds", Some(Durations { wall: M, cpu: M, build: InvalidOrder }), Some(3.0), Some(Durations { wall: M, cpu: M, build: InvalidOrder }), 1.5, 0.25, None),
        ("measured build without seconds not observed", Some(Durations { wall: M, cpu: M, build: M }), None, Some(Durations { wall: M, cpu: M, build: NotObserved }), 1.5, 0.25, None),
        ("nothing measured", Some(Durations { wall: InvalidOrder, cpu: Pending, build: NotApplicable }), Some(3.0), Some(Durations { wall: InvalidOrder, cpu: Pending, build: NotApplicable }), 0.0, 0.0, None),
    ];
    for (case, words, build_seconds, words_after, wall, cpu, build_after) in rows {
        let mut receipt = fixture_receipt();
        receipt.durations = words;
        receipt.time.build_seconds = build_seconds;
        normalise_times(&mut receipt);
        assert_eq!(receipt.durations, words_after, "{case}");
        assert_eq!((receipt.time.wall_seconds, receipt.time.cpu_seconds, receipt.time.build_seconds), (wall, cpu, build_after), "{case}");
    }
}
