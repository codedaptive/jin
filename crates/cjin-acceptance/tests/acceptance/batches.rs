// codechi:test rit
//! At most 60 tests run in one proof; the rest are left for the next, which answers the 60 from their results.

use super::*;

fn add_batch(repo: &Repo, lang: Language, name: &str, size: usize) {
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

both!(sixty_one_new_tests_run_in_two_proofs, |lang| {
    let repo = lang.sample();
    repo.record(1);
    add_batch(&repo, lang, "extra", 61);
    let first = repo.json(&["prove"], 5);
    assert_eq!((first["ran"].as_u64(), first["remaining"].as_u64()), (Some(60), Some(1)), "{first}");
    let next = repo.json(&["prove"], 0);
    assert_eq!((next["ran"].as_u64(), next["answered"].as_u64()), (Some(1), Some(60)), "{next}");
});
