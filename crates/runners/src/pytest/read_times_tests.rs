use super::read_times::read_times;
use crate::text::RunLog;
use crate::TestTime;

#[test]
fn sums_reported_phases_in_first_seen_order_only_inside_durations() {
    for (text, expected) in [
        (
            "test_a.py::test_a PASSED [ 50%]
             test_a.py::test_z PASSED [100%]
             ===== slowest durations =====
             0.75s call     test_a.py::test_z
             0.50s call     test_a.py::test_a
             0.25s setup    test_a.py::test_z
             0.25s teardown test_a.py::test_z

             (2 durations < 0.005s hidden.  Use -vv to show these durations.)
             ===== 2 passed in 1.80s =====",
            vec![("test_a.py::test_z", 1.25), ("test_a.py::test_a", 0.5)],
        ),
        ("===== slowest 5 durations =====\n0.50s call     a.py::test_x[a b]", vec![("a.py::test_x[a b]", 0.5)]),
        ("===== slowest test durations =====\n0.25s setup    a.py::test_y", vec![("a.py::test_y", 0.25)]),
        ("===== slowest 2 test durations =====\n0.50s call     a.py::test_z", vec![("a.py::test_z", 0.5)]),
        ("a.py::test_x PASSED\n===== 1 passed in 1.00s =====", vec![]),
        (
            "9.00s call     before
             ===== slowest durations =====
             1.00s call     a.py::test_a
             ===== short test summary info =====
             8.00s call     after",
            vec![("a.py::test_a", 1.0)],
        ),
    ] {
        let times: Vec<_> = expected.into_iter().map(|(name, seconds)| TestTime { name: name.into(), seconds }).collect();
        assert_eq!(read_times(&RunLog::text(text)), times, "{text}");
    }
}
