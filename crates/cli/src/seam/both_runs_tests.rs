use super::both_runs::both_runs;
use procio::{Unseen, UnseenWhy};
use receipts::{Outcome, Verdict as R};
use runners::{CheckRun, LearnRun};
use std::path::PathBuf;

// (verdict, moved results, left out, ignored, unseen program, read error)
type Parts<'a> = (R, Option<&'a str>, &'a [&'a str], &'a [&'a str], Option<&'a str>, Option<&'a str>);

fn run((verdict, moved, left_out, ignored, unseen, read_error): Parts) -> LearnRun {
    let strings = |paths: &[&str]| paths.iter().map(|p| p.to_string()).collect();
    LearnRun {
        run: CheckRun {
            outcome: Outcome { verdict, reason: String::new(), exit_code: None },
            moved_results: moved.map(PathBuf::from),
            ..CheckRun::default()
        },
        left_out: strings(left_out),
        ignored: strings(ignored),
        unseen: unseen.iter().map(|p| Unseen { program: p.into(), why: UnseenWhy::Protected }).collect(),
        read_error: read_error.map(str::to_string),
    }
}

#[test]
fn both_runs_joins_the_reads_and_keeps_the_second_runs_verdict() {
    let first_moved = "/r/.jin/moved-results/1/a.xml";
    // (case, first, second, expected)
    let rows: [(&str, Parts, Parts, Parts); 6] = [
        (
            "second verdict, both reads, second unseen",
            (R::Failed, None, &["fixtures/a", "lib/c"], &["gen/x"], Some("/usr/bin/cc"), None),
            (R::Proven, None, &["fixtures/a", "data/b"], &["gen/y"], None, None),
            (R::Proven, None, &["data/b", "fixtures/a", "lib/c"], &["gen/x", "gen/y"], None, None),
        ),
        (
            "a folder names its paths",
            (R::Proven, None, &["data/one", "data/two", "lib/c"], &[], None, None),
            (R::Proven, None, &["data", "lib/cd"], &[], None, None),
            (R::Proven, None, &["data", "lib/c", "lib/cd"], &[], None, None),
        ),
        (
            "first moved results kept",
            (R::Proven, Some(first_moved), &[], &[], None, None),
            (R::Proven, Some("/r/.jin/moved-results/2/a.xml"), &[], &[], None, None),
            (R::Proven, Some(first_moved), &[], &[], None, None),
        ),
        (
            "second moved results when first has none, second unseen kept",
            (R::Proven, None, &[], &[], Some("/usr/bin/cc"), None),
            (R::Failed, Some("/r/m/a.xml"), &[], &[], Some("/usr/bin/ld"), None),
            (R::Failed, Some("/r/m/a.xml"), &[], &[], Some("/usr/bin/ld"), None),
        ),
        (
            "first read error when second has none",
            (R::Proven, None, &[], &[], None, Some("first error")),
            (R::Proven, None, &[], &[], None, None),
            (R::Proven, None, &[], &[], None, Some("first error")),
        ),
        (
            "second read error kept",
            (R::Proven, None, &[], &[], None, Some("first error")),
            (R::Proven, None, &[], &[], None, Some("second error")),
            (R::Proven, None, &[], &[], None, Some("second error")),
        ),
    ];
    for (case, first, second, expected) in rows {
        assert_eq!(both_runs(run(first), run(second)), run(expected), "{case}");
    }
}
