#![cfg(any(target_os = "macos", target_os = "linux"))]

use std::fs;

use serde_json::Value;

use super::scratch_repo::Scratch;

#[test]
fn results_kept_verb_reports_earlier_file() {
    let cases: [(&str, &[&str], bool, bool); 5] = [
        ("run plain", &["run", "demo", "--fresh"], false, true),
        ("run json", &["run", "demo", "--fresh", "--json"], true, true),
        ("learn plain", &["learn", "demo"], false, true),
        ("learn json", &["learn", "demo", "--json"], true, true),
        ("run json no earlier file", &["run", "demo", "--json"], true, false),
    ];
    let mut failures = Vec::new();
    for (name, args, json, earlier) in cases {
        let result = std::panic::catch_unwind(|| {
            let repo = Scratch::repo();
            repo.write("jin.toml", "[[check]]\nid = \"demo\"\nrunner = \"junit\"\nresults = \"out/results.xml\"\nrun = [\"sh\", \"-c\", \"mkdir -p out && cp fixture.xml out/results.xml\"]\n");
            repo.write("fixture.xml", "<testsuite tests=\"1\"><testcase name=\"passing\"/></testsuite>\n");
            repo.commit("junit fixture");
            if earlier {
                repo.write("out/results.xml", "earlier contents\n");
            }
            let (code, out, err) = repo.run(args);
            // On macOS learn cannot watch /bin/sh, so it says so and exits 3 (spec s8); its report still names the file.
            if args[0] == "run" {
                assert_eq!(code, 0, "{name}: {out} {err}");
            }
            let path = if json {
                let answer: Value = serde_json::from_str(&out).unwrap();
                let field = answer["checks"][0].get("moved_results");
                assert!(field.is_some(), "{name}: missing moved_results: {out}");
                if !earlier {
                    assert_eq!(field, Some(&Value::Null), "{name}: {out}");
                    return;
                }
                assert!(field.and_then(Value::as_str).is_some(), "{name}: {out}");
                field.unwrap().as_str().unwrap().to_owned()
            } else {
                let path = out.lines().find_map(|line| line.strip_prefix("  earlier results moved to: "));
                assert!(path.is_some(), "{name}: missing earlier results line: {out}");
                path.unwrap().to_owned()
            };
            assert!(path.starts_with(".jin/moved-results/") && path.ends_with("/results.xml"), "{name}: {path}");
            assert!(!path.contains('\\'), "{name}: {path}");
            assert_eq!(fs::read_to_string(repo.0.join(&path)).unwrap(), "earlier contents\n", "{name}: {path}");
        });
        if result.is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "results-kept cases failed: {failures:?}");
}
