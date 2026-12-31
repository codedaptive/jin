// codechi:test validation
//! Every selected test runs in one proof, however many there are (ruling 47).

use super::*;

fn add_tests(repo: &Repo, lang: Language, name: &str, size: usize) {
    match lang {
        Rust => {
            let cases: String = (0..size)
                .map(|i| format!("#[test] fn test_{name}_{i}() {{}}\n"))
                .collect();
            repo.write(&format!("suite/tests/{name}.rs"), &cases);
        }
        Python => repo.write(
            &format!("suite/test_{name}.py"),
            &format!("import pytest\n@pytest.mark.parametrize('i',range({size}))\ndef test_{name}(i): assert i >= 0\n"),
        ),
    }
    repo.git(&["add", "suite"]);
}

both!(sixty_one_new_tests_run_in_one_proof, |lang| {
    let repo = lang.sample();
    repo.record(1);
    add_tests(&repo, lang, "extra", 61);
    let first = repo.json(&["prove"], 0);
    assert_eq!((first["ran"].as_u64(), first["remaining"].as_u64()), (Some(61), Some(0)), "{first}");
});
