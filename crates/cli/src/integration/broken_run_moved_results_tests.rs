#![cfg(any(target_os = "macos", target_os = "linux"))]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use super::scratch_repo::Scratch;

/// Makes the directory writable again on drop, even on panic, so `Scratch::drop`'s `remove_dir_all` can succeed.
struct RestorePermissions(PathBuf);

impl Drop for RestorePermissions {
    fn drop(&mut self) {
        let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o755));
    }
}

#[test]
fn run_whose_receipt_cannot_be_kept_is_broken_and_names_the_moved_results_file() {
    let id = procio::run(&procio::Cmd { args: vec!["-u".into()], ..procio::Cmd::new("id") }).unwrap();
    assert_eq!(id.code, Some(0), "{id:?}");
    if id.stdout == b"0\n" {
        eprintln!("skipping: root ignores the receipt directory's write permissions");
        return;
    }

    let repo = Scratch::repo();
    let _restore = RestorePermissions(repo.0.join(".jin/receipts"));
    repo.write("jin.toml", "[[check]]\nid = \"demo\"\nrunner = \"junit\"\nresults = \"out/results.xml\"\nrun = [\"sh\", \"-c\", \"mkdir -p out && cp fixture.xml out/results.xml && chmod a-w .jin/receipts\"]\n");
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
