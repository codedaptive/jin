#![cfg(any(target_os = "macos", target_os = "linux"))]

use super::scratch_repo::Scratch;

#[test]
#[ignore]
fn helper_reads_fixture() {
    if std::env::var_os("JIN_CLI_LEARN_HELPER").is_some() {
        std::fs::read("fixtures/data.txt").unwrap();
    }
}

#[test]
fn learn_verb_reports_reads_outside_cover_and_honors_also() {
    let mut failures = Vec::new();
    for (also, expected) in [(false, 2), (true, 0)] {
        let result = std::panic::catch_unwind(|| {
            let repo = Scratch::repo();
            let command = vec![
                std::env::current_exe().unwrap().to_str().unwrap().to_owned(),
                "--ignored".into(), "--exact".into(),
                "integration::learn_verb_tests::helper_reads_fixture".into(),
                "--nocapture".into(), "--test-threads=1".into(),
            ];
            repo.write("src/main.txt", "source");
            repo.write("fixtures/data.txt", "fixture");
            repo.write("fixtures/other.txt", "not read");
            repo.write("jin.toml", &format!(
                "[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = {command:?}\ncovers = [\"src/\"]\n{}env = {{ JIN_CLI_LEARN_HELPER = \"1\" }}\n",
                if also { "also = [\"fixtures/data.txt\"]\n" } else { "" },
            ));
            repo.commit("learn fixture");
            let (code, out, err) = repo.run(&["learn"]);
            assert_eq!(code, expected, "also={also}: {out} {err}");
            if !also {
                assert!(out.contains("add \"fixtures/data.txt\" to also"), "also={also}: {out} {err}");
                assert!(out.contains("jin.toml:"), "also={also}: {out} {err}");
            }
        });
        if result.is_err() {
            failures.push(also);
        }
    }
    assert!(failures.is_empty(), "learn cases failed for also={failures:?}");
}
