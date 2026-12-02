use super::fixture_receipt::fixture_receipt;
use super::{receipt_times, DurationWord, Durations, TimeAnswer};

#[test]
fn each_time_answers_from_its_word_or_from_the_old_numbers() {
    use DurationWord::{InvalidOrder, Measured as M, NotApplicable, NotObserved, Pending};
    use TimeAnswer as A;
    // The fixture's wall is 1.5 and its CPU 0.25.
    type Row = (&'static str, Option<Durations>, Option<f64>, Durations<TimeAnswer>);
    let rows: [Row; 18] = [
        ("old with build", None, Some(3.0), Durations { wall: A::Measured(1.5), cpu: A::Measured(0.25), build: A::Measured(3.0) }),
        ("old without build", None, None, Durations { wall: A::Measured(1.5), cpu: A::Measured(0.25), build: A::NotObserved }),
        ("all measured", Some(Durations { wall: M, cpu: M, build: M }), Some(3.0), Durations { wall: A::Measured(1.5), cpu: A::Measured(0.25), build: A::Measured(3.0) }),
        ("measured build without seconds", Some(Durations { wall: M, cpu: M, build: M }), None, Durations { wall: A::Measured(1.5), cpu: A::Measured(0.25), build: A::NotObserved }),
        ("wall pending", Some(Durations { wall: Pending, cpu: M, build: M }), Some(3.0), Durations { wall: A::Pending, cpu: A::Measured(0.25), build: A::Measured(3.0) }),
        ("wall not observed", Some(Durations { wall: NotObserved, cpu: M, build: M }), Some(3.0), Durations { wall: A::NotObserved, cpu: A::Measured(0.25), build: A::Measured(3.0) }),
        ("wall not applicable", Some(Durations { wall: NotApplicable, cpu: M, build: M }), Some(3.0), Durations { wall: A::NotApplicable, cpu: A::Measured(0.25), build: A::Measured(3.0) }),
        ("wall invalid order", Some(Durations { wall: InvalidOrder, cpu: M, build: M }), Some(3.0), Durations { wall: A::InvalidOrder, cpu: A::Measured(0.25), build: A::Measured(3.0) }),
        ("cpu pending", Some(Durations { wall: M, cpu: Pending, build: M }), Some(3.0), Durations { wall: A::Measured(1.5), cpu: A::Pending, build: A::Measured(3.0) }),
        ("cpu not observed", Some(Durations { wall: M, cpu: NotObserved, build: M }), Some(3.0), Durations { wall: A::Measured(1.5), cpu: A::NotObserved, build: A::Measured(3.0) }),
        ("cpu not applicable", Some(Durations { wall: M, cpu: NotApplicable, build: M }), Some(3.0), Durations { wall: A::Measured(1.5), cpu: A::NotApplicable, build: A::Measured(3.0) }),
        ("cpu invalid order", Some(Durations { wall: M, cpu: InvalidOrder, build: M }), Some(3.0), Durations { wall: A::Measured(1.5), cpu: A::InvalidOrder, build: A::Measured(3.0) }),
        ("build pending", Some(Durations { wall: M, cpu: M, build: Pending }), Some(3.0), Durations { wall: A::Measured(1.5), cpu: A::Measured(0.25), build: A::Pending }),
        ("build not observed", Some(Durations { wall: M, cpu: M, build: NotObserved }), Some(3.0), Durations { wall: A::Measured(1.5), cpu: A::Measured(0.25), build: A::NotObserved }),
        ("build not applicable", Some(Durations { wall: M, cpu: M, build: NotApplicable }), Some(3.0), Durations { wall: A::Measured(1.5), cpu: A::Measured(0.25), build: A::NotApplicable }),
        ("build invalid order", Some(Durations { wall: M, cpu: M, build: InvalidOrder }), Some(3.0), Durations { wall: A::Measured(1.5), cpu: A::Measured(0.25), build: A::InvalidOrder }),
        ("build pending without seconds", Some(Durations { wall: M, cpu: M, build: Pending }), None, Durations { wall: A::Measured(1.5), cpu: A::Measured(0.25), build: A::Pending }),
        ("nothing measured", Some(Durations { wall: Pending, cpu: NotApplicable, build: InvalidOrder }), None, Durations { wall: A::Pending, cpu: A::NotApplicable, build: A::InvalidOrder }),
    ];
    for (case, words, build_seconds, expected) in rows {
        let mut receipt = fixture_receipt();
        receipt.durations = words;
        receipt.time.build_seconds = build_seconds;
        assert_eq!(receipt_times(&receipt), expected, "{case}");
    }
}
