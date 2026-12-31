// codechi:test rit
use super::*;
use cjin_rows::WT;

#[test]
fn interpreter_starts_cover_every_tracked_file() {
    let tracked = [
        "sample/test_a.py", "pkg/__init__.py", "pkg/tool.py", "pkg/helpers.py", "sample/data.txt", "other.txt",
    ];
    let mut failed = Vec::new();
    for (label, body, notes_expected, helpers_expected, other_expected) in [
        (
            "interpreter",
            "import subprocess, sys\ndef test_one():\n    subprocess.run([sys.executable, '-m', 'pkg.tool'], check=True)\n",
            1, Some(true), true,
        ),
        (
            "cp only",
            "import os, subprocess, tempfile\ndef test_one():\n    subprocess.run(['cp', 'sample/data.txt', os.path.join(tempfile.gettempdir(), 'copy.txt')], check=True)\n",
            0, None, false,
        ),
        (
            "tool's own run",
            "import sys\nsys.path.insert(0, '.')\nfrom pkg import helpers\ndef test_one():\n    assert helpers.N == 1\n",
            0, Some(true), false,
        ),
    ] {
        let row = std::panic::catch_unwind(|| {
            fixture("pytest", &tracked, |ctx| {
                let top = ctx.evaluator.top();
                std::fs::create_dir_all(top.join("pkg")).unwrap();
                for (file, contents) in tracked.iter().zip([
                    body, "", "from pkg import helpers\nassert helpers.N == 1\n", "N = 1\n", "data\n", "other\n",
                ]) {
                    std::fs::write(top.join(file), contents).unwrap();
                }
                std::fs::create_dir_all(ctx.state).unwrap();
                tracer_fake::settle(top, Some(ctx.state));
                let case = TestCase::parse(ID, &ctx.config.runners[0]).unwrap();
                let runner = Pytest::new(ctx);
                let result = runner.run(&case).unwrap();
                assert_passed(&result);
                let notes = runner.notes();
                let unknown: Vec<_> = notes.iter().filter(|note| note.contains("(inputs not known)")).collect();
                assert_eq!(unknown.len(), notes_expected, "{label}: {notes:?}");
                for note in unknown {
                    assert!(note.contains(ID), "{label}: {note}");
                }
                for (file, expected) in [("pkg/helpers.py", helpers_expected), ("other.txt", Some(other_expected))] {
                    if let Some(expected) = expected {
                        let row = ctx.evaluator.now(WT, file);
                        let covered = result.rows.contains(&row)
                            || result.group.iter().any(|(_, _, members)| members.contains(&row));
                        assert_eq!(covered, expected, "{label}: {file}");
                    }
                }
            });
        });
        if row.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
