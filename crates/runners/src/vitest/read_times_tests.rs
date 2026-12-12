use super::read_times::read_times;
use crate::text::RunLog;
use crate::TestTime;

const RAN_TWICE: &str = concat!(
    " ✓ src/a.test.ts > a > settles 3ms\n",
    " ✓ src/a.test.ts > a > plain\n",
    " × src/a.test.ts > a > breaks 5ms (retry x2)\n",
    "   → expected 1 to be 2\n",
    " ✓ src/a.test.ts > a > settles 40ms (repeat x3)\n",
    "\n",
    "⎯⎯⎯⎯⎯⎯⎯ Failed Tests 1 ⎯⎯⎯⎯⎯⎯⎯\n",
    "\n",
    " FAIL  src/a.test.ts > a > breaks\n",
);

fn time(name: &str, seconds: f64) -> TestTime {
    TestTime { name: name.to_string(), seconds }
}

#[test]
fn read_times_gives_each_verbose_line_that_ran_its_seconds() {
    let sum = |test: &str| format!("src/sum.test.ts > sum > {test}");
    let rows: [(&str, &str, Vec<TestTime>); 4] = [
        (
            "verbose reporter, recorded vitest 5: skip and todo give none",
            include_str!("samples/verbose_v5.txt"),
            vec![time(&sum("adds 1 + 2 = 3"), 0.001), time(&sum("subtracts"), 0.004)],
        ),
        (
            "verbose reporter: retry mark, project label, place and heap used",
            include_str!("samples/verbose.txt"),
            vec![
                time(&sum("adds 1 + 2 = 3"), 0.001),
                time(&sum("adds 2 + 2 = 4"), 0.0),
                time("src/clock.test.ts > clock > waits 5ms", 0.007),
                time(&sum("subtracts"), 0.004),
                time("src/types.test-d.ts > types > infers", 0.002),
            ],
        ),
        (
            "no duration gives none; a name seen again keeps the later seconds in place",
            RAN_TWICE,
            vec![time("src/a.test.ts > a > settles", 0.04), time("src/a.test.ts > a > breaks", 0.005)],
        ),
        ("default reporter's FAIL lines give none", include_str!("samples/failed_default.txt"), vec![]),
    ];
    for (case, log, expected) in rows {
        assert_eq!(read_times(&RunLog::text(log)), expected, "{case}");
    }
}
