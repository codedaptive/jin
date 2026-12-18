// codechi:test zut
use super::libtest_runs;

#[test]
fn libtest_runs_fit_the_measured_command() {
    let modules: Vec<_> = (0..250).map(|i| format!("m{}::t{i}", i % 3)).collect();
    let ten = vec!["m::t0", "m::t1", "m::t2", "m::t3", "m::t4", "m::t5", "m::t6", "m::t7", "m::t8", "m::t9"];
    for (names, listed, fixed, limit, expected, line) in [
        (vec!["a", "b", "c"], None, 50, 1000,
            vec![(0..3, vec!["a", "b", "c", "--exact"])], None),
        (ten, None, 0, 72, vec![
            (0..4, vec!["m::t0", "m::t1", "m::t2", "m::t3", "--exact"]),
            (4..8, vec!["m::t4", "m::t5", "m::t6", "m::t7", "--exact"]),
            (8..10, vec!["m::t8", "m::t9", "--exact"]),
        ], Some("x.rs: its cargo command line is longer than the platform allows, so its 10 tests ran as 3 runs.")),
        (modules.iter().map(String::as_str).collect(), Some(modules.as_slice()), 0, 100_000,
            vec![(0..250, vec!["m0::", "m1::", "m2::"])], None),
        (vec!["long_name", "a", "b"], None, 20, 53,
            vec![(0..1, vec!["long_name", "--exact"]), (1..2, vec!["a", "--exact"]), (2..3, vec!["b", "--exact"])],
            Some("x.rs: its cargo command line is longer than the platform allows, so its 3 tests ran as 3 runs.")),
    ] {
        let (runs, note) = libtest_runs("x.rs", &names, listed, fixed, limit);
        let actual: Vec<_> = runs.iter().map(|run| {
            (run.cases.clone(), run.args.iter().map(String::as_str).collect::<Vec<_>>())
        }).collect();
        assert_eq!((actual, note.as_deref()), (expected, line), "limit {limit}");
    }
}
