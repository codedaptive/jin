#![cfg(any(target_os = "macos", target_os = "linux"))]

use std::fs;

use super::scratch_repo::Scratch;

#[test]
fn run_whose_receipt_cannot_be_kept_is_broken_and_names_the_moved_results_file() {
    let repo = Scratch::repo();
    repo.write("jin.toml", "[[check]]\nid = \"demo\"\nrunner = \"junit\"\nresults = \"out/results.xml\"\nrun = [\"sh\", \"-c\", \"mkdir -p out && cp fixture.xml out/results.xml && rm -r .jin/receipts && : > .jin/receipts\"]\n");
    repo.write("fixture.xml", "<testsuite tests=\"1\"><testcase name=\"passing\"/></testsuite>\n");
    repo.commit("junit fixture");
    repo.write("out/results.xml", "earlier contents\n");

    let (_code, out, err) = repo.run(&["run", "demo", "--fresh", "--json"]);
    let answer: serde_json::Value = serde_json::from_str(&out).unwrap_or_else(|error| panic!("{error}: {out} {err}"));
    assert_eq!(answer["checks"][0]["verdict"], "broken", "{out} {err}");
    let path = answer["checks"][0]["moved_results"].as_str().unwrap_or_else(|| panic!("{out} {err}"));
    assert!(path.starts_with(".jin/moved-results/") && path.ends_with("/results.xml"), "{out} {err}");
    assert_eq!(fs::read_to_string(repo.0.join(path)).unwrap_or_else(|error| panic!("{error}: {out} {err}")), "earlier contents\n", "{out} {err}");
}
