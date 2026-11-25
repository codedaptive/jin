use super::wired_proven::wired_proven;
use super::SeamError;
use crate::args::ProvenArgs;
use crate::integration::publish_receipt::publish_receipt;
use crate::integration::scratch_repo::Scratch;
use crate::report::Problem;
use receipts::{FailingTest, Verdict};
use std::fs;

fn proven_at(repo: &Scratch, commit: &str) -> Result<Vec<crate::report::CheckReport>, SeamError> {
    wired_proven(&repo.0, &ProvenArgs { commit: commit.to_string(), ..Default::default() })
}

/// Commits everything in `repo` and gives the commit's full id.
fn commit_all(repo: &Scratch) -> String {
    assert_eq!(repo.git(&["add", "-A"]).code, Some(0));
    let output = repo.git(&["-c", "user.name=zit", "-c", "user.email=zit@example.invalid", "commit", "-q", "-m", "c"]);
    assert_eq!(output.code, Some(0), "{output:?}");
    let output = repo.git(&["rev-parse", "HEAD"]);
    String::from_utf8(output.stdout).unwrap().trim().to_string()
}

#[test]
fn wired_proven_outside_git_is_not_a_repository() {
    let outside = Scratch::new();
    assert_eq!(proven_at(&outside, "HEAD"), Err(SeamError::NotGitRepo));
}

#[test]
fn wired_proven_commit_with_no_check_file_has_nothing_to_prove() {
    let repo = Scratch::repo();
    repo.write("src/a.txt", "one\n");
    let first = commit_all(&repo);
    repo.write("tensile.toml", "[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = \"true\"\n");
    commit_all(&repo);
    assert_eq!(proven_at(&repo, "HEAD~1"), Err(SeamError::NoCheckFileAt(first)));
}

#[test]
fn wired_proven_a_file_that_is_not_a_receipt_is_a_problem() {
    let repo = Scratch::repo();
    repo.write("tensile.toml", "[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = \"true\"\n");
    repo.write("validation/tensile/demo/0123456789abcdef.json", "not json\n");
    commit_all(&repo);
    let problem = Problem {
        file: "validation/tensile/demo/0123456789abcdef.json".into(),
        line: 1,
        col: 1,
        what: "is not JSON, so it is not a receipt".into(),
        fix: "only tn writes under validation/tensile/: restore the file from git, or remove it".into(),
    };
    assert_eq!(proven_at(&repo, "HEAD"), Err(SeamError::Problems(vec![problem])));
}

macro_rules! package_problem_case {
    ($name:ident, $file:literal) => {
        #[test]
        fn $name() {
            let repo = Scratch::repo();
            repo.write($file, "[[check]]\nid = \"app\"\nrun = \"cargo test\"\ncovers = \"package\"\npackage = \"gone\"\n");
            repo.write("Cargo.toml", "[package]\nname = \"app\"\n");
            commit_all(&repo);
            let problem = Problem {
                file: $file.into(),
                line: 2,
                col: 6,
                what: "cannot resolve a check's package cover: no Cargo.toml git sees has a package named `gone`".into(),
                fix: "name the paths in covers, or add them with also".into(),
            };
            assert_eq!(proven_at(&repo, "HEAD"), Err(SeamError::Problems(vec![problem])));
        }
    };
}

macro_rules! disputed_folder_cases {
    ($( $name:ident: $legacy:expr; )*) => {$(
        #[test]
        fn $name() {
            let repo = Scratch::repo();
            let check = "[[check]]\nid = \"Unit\"\nkind = \"command\"\nrun = \"git status\"\n";
            repo.write(".gitignore", "/.tensile/\n");
            repo.write("tensile.toml", check);
            repo.write("src/a.txt", "one\n");
            let older = publish_receipt(&repo.0, check, Verdict::Proven, &[]);
            let dir = repo.0.join("validation/tensile/unit-4e545960f1bffc13");
            assert!(dir.is_dir());
            let mut receipt = receipts::read_receipt_file(&dir.join(format!("{older}.json"))).unwrap();
            assert!(dir.join(format!("tests-{}.txt", receipt.tests.list)).is_file());
            receipt.time.started_ms += 1;
            receipt.outcome.verdict = Verdict::Failed;
            receipt.outcome.exit_code = Some(1);
            receipt.tests.passed = 0;
            receipt.tests.failed = 1;
            receipt.tests.failures.push(FailingTest { name: "t_alpha".into(), place: String::new(), message: String::new() });
            let sealed = receipts::seal_receipt_built(receipt, crate::build_id::this_build());
            fs::write(dir.join(format!("{}.json", sealed.receipt.id)), sealed.text).unwrap();
            if $legacy {
                fs::rename(&dir, repo.0.join("validation/tensile/Unit")).unwrap();
            }
            commit_all(&repo);
            let reports = proven_at(&repo, "HEAD").unwrap();
            let report = reports.iter().find(|report| report.id == "Unit").unwrap();
            assert_eq!(report.disputed, vec!["t_alpha"]);
        }
    )*};
}

disputed_folder_cases! {
    wired_proven_disputed_tests_mapped: false;
    wired_proven_disputed_tests_legacy: true;
}

package_problem_case!(wired_proven_an_unresolvable_package_cover_is_a_check_file_problem, "tensile.toml");
package_problem_case!(wired_proven_nested_unresolvable_package_cover_is_a_check_file_problem, "sub/tensile.toml");
