use super::{case_evidence, write_file, World};

/// A row: its name, the files to write, texts the evidence holds, texts it does not hold, the whole evidence when
/// pinned.
type Row<'a> = (&'a str, Vec<(&'a str, &'a str)>, &'a [&'a str], &'a [&'a str], Option<&'a str>);

#[test]
fn case_evidence_gives_the_tail_of_each_jin_log() {
    let long: String = (1..=40).map(|i| format!("line {i}\n")).collect();
    let libtest = "test result: FAILED. 0 passed; 1 failed\ntest t ... ok\n     Running unittests src/lib.rs (target/debug/deps/demo-1)\n";
    let rows: [Row; 6] = [
        ("no logs", vec![("r/src/lib.rs", "fn f() {}\n")], &[], &[], Some("")),
        (
            "two logs in path order",
            vec![("r/.jin/logs/b.log", "second\n"), ("r/.jin/logs/a.log", "first\n\n")],
            &[],
            &[],
            Some("| == r/.jin/logs/a.log\n| first\n|\n| == r/.jin/logs/b.log\n| second"),
        ),
        (
            "a 40-line log keeps its last 30 lines",
            vec![("r/.jin/logs/long.log", long.as_str())],
            &["| == r/.jin/logs/long.log\n| line 11\n", "| line 40"],
            &["line 10\n"],
            None,
        ),
        ("a nested repo", vec![("a/b/.jin/logs/n.log", "deep\n")], &[], &[], Some("| == a/b/.jin/logs/n.log\n| deep")),
        ("a log under target", vec![("r/target/.jin/logs/t.log", "built\n")], &[], &[], Some("")),
        (
            "libtest lines are fenced",
            vec![("r/.jin/logs/cargo.log", libtest)],
            &[],
            &[],
            Some(concat!(
                "| == r/.jin/logs/cargo.log\n",
                "| test result: FAILED. 0 passed; 1 failed\n",
                "| test t ... ok\n",
                "|      Running unittests src/lib.rs (target/debug/deps/demo-1)"
            )),
        ),
    ];
    for (row, files, has, lacks, whole) in rows {
        let w = World::new();
        for (rel, text) in files {
            write_file(&w.root, rel, text);
        }
        let evidence = case_evidence(&w.root);
        if let Some(whole) = whole {
            assert_eq!(evidence, whole, "{row}");
        }
        for text in has {
            assert!(evidence.contains(text), "{row}: {text:?} missing from {evidence:?}");
        }
        for text in lacks {
            assert!(!evidence.contains(text), "{row}: {text:?} present in {evidence:?}");
        }
        for line in evidence.lines().map(str::trim) {
            assert!(!line.starts_with("test ") && !line.starts_with("Running"), "{row}: {line:?} reads as libtest");
        }
    }
}
