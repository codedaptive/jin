// codechi:test rit
use super::*;
use cjin_rows::WT;

const FILES: [&str; 5] = ["sample/test_a.py", "sample/conftest.py", "lib/pkg/__init__.py", "lib/pkg/value.py", "data.py"];

fn with_package(check: impl FnOnce(TestRun, &dyn cjin_rows::RowSource)) {
    fixture("pytest", &FILES, |ctx| {
        let top = ctx.evaluator.top();
        std::fs::create_dir_all(top.join("lib/pkg")).unwrap();
        let sources = [
            "def test_one():\n    import pkg\n    assert open('data.py').read() == pkg.value.N",
            "import sys\nsys.path.insert(0, 'lib')\nimport pkg",
            "from . import value",
            "N = 'ok'",
            "ok",
        ];
        for (file, source) in FILES.iter().zip(sources) {
            std::fs::write(top.join(file), source).unwrap();
        }
        check(passing(ctx, ID), ctx.evaluator);
    });
}

#[test]
fn modules_found_on_an_inserted_path_are_registered_by_content() {
    with_package(|result, evaluator| {
        for file in FILES {
            assert!(result.rows.contains(&evaluator.now(WT, file)), "{file}");
        }
    });
}

#[test]
fn bytecode_is_not_a_registered_input() {
    with_package(|result, _| assert!(!result.rows.iter().any(|r| r.name.contains("__pycache__/"))));
}

#[test]
fn importing_a_package_does_not_write_bytecode_in_the_worktree() {
    with_package(|_, evaluator| assert!(!evaluator.top().join("lib/pkg/__pycache__").exists()));
}
