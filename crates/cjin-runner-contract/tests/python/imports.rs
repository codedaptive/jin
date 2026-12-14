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
fn a_cached_import_still_links_the_test_to_the_package() {
    with_package(|result, _| assert!(result.imports.contains(&(FILES[0].into(), FILES[2].into()))));
}

#[test]
fn a_relative_import_links_the_package_to_its_child() {
    with_package(|result, _| assert!(result.imports.contains(&(FILES[2].into(), FILES[3].into()))));
}

#[test]
fn registered_imports_from_conftest_survive_even_when_unreachable_from_the_test() {
    with_package(|result, _| assert!(result.imports.contains(&(FILES[1].into(), FILES[2].into()))));
}

#[test]
fn opening_python_source_as_data_creates_no_import() {
    with_package(|result, _| assert!(!result.imports.iter().any(|(from, to)| from == "data.py" || to == "data.py")));
}

#[test]
fn bytecode_is_not_a_registered_input() {
    with_package(|result, _| assert!(!result.rows.iter().any(|r| r.name.contains("__pycache__/"))));
}

#[test]
fn importing_a_package_does_not_write_bytecode_in_the_worktree() {
    with_package(|_, evaluator| assert!(!evaluator.top().join("lib/pkg/__pycache__").exists()));
}
