use super::seam_answer;
use crate::report::Problem;
use crate::seam::SeamError;

#[test]
fn not_a_git_repository_is_a_usage_exit() {
    let rows: &[(&str, SeamError, bool, &str)] = &[
        (
            "no repository",
            SeamError::NotGitRepo,
            false,
            "ccjin: not a git repository\nnext: run ccjin inside a git repository\n",
        ),
        (
            "jj not colocated",
            SeamError::NotColocatedJj,
            false,
            "ccjin: not a git repository\nnext: run in a colocated jj folder or a git checkout\n",
        ),
        (
            "jj not colocated, json",
            SeamError::NotColocatedJj,
            true,
            "{\"verb\":\"status\",\"error\":\"not a git repository\",\"exit\":2,\
             \"next\":\"run in a colocated jj folder or a git checkout\"}\n",
        ),
    ];
    let mut failures = Vec::new();
    for (name, e, json, want) in rows {
        let a = seam_answer(e, "status", *json);
        if a.code != 2 || a.stdout != *want {
            failures.push(format!("{name}: exit {}, stdout {:?}", a.code, a.stdout));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn an_unresolved_commit_names_it() {
    let a = seam_answer(&SeamError::CommitUnresolved("abc123".into()), "proven", false);
    assert_eq!(a.code, 2);
    assert_eq!(a.stdout, "ccjin: commit abc123 does not resolve\nnext: name a commit that resolves: git log\n");
}

#[test]
fn no_check_file_json_carries_exit_and_next() {
    let a = seam_answer(&SeamError::NoCheckFile { untracked: vec![], ran_in: String::new() }, "run", true);
    assert_eq!(a.code, 2);
    assert_eq!(
        a.stdout,
        "{\"verb\":\"run\",\"error\":\"no jin.toml here\",\"exit\":2,\
         \"next\":\"add a jin.toml, or run one command: ccjin run -- <command>\"}\n"
    );
}

#[test]
fn an_untracked_check_file_is_named_with_git_add_next() {
    let e = SeamError::NoCheckFile { untracked: vec!["jin.toml".to_string()], ran_in: "sub".to_string() };
    let rows: &[(&str, bool, &str)] = &[
        (
            "plain, from sub",
            false,
            "ccjin: jin.toml is not tracked, so ccjin does not read it\n\
             next: git add ../jin.toml, then: ccjin checks\n",
        ),
        (
            "json, from sub",
            true,
            "{\"verb\":\"run\",\"error\":\"not tracked\",\"paths\":[\"jin.toml\"],\"exit\":2,\
             \"next\":\"git add ../jin.toml, then: ccjin checks\"}\n",
        ),
    ];
    let mut failures = Vec::new();
    for (name, json, want) in rows {
        let a = seam_answer(&e, "run", *json);
        if a.code != 2 || a.stdout != *want {
            failures.push(format!("{name}: exit {}, stdout {:?}", a.code, a.stdout));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn problems_are_answered_as_a_report_of_them() {
    let p = Problem {
        file: "jin.toml".into(),
        line: 4,
        col: 1,
        what: "unknown key cmd".into(),
        fix: "use command".into(),
    };
    let a = seam_answer(&SeamError::Problems(vec![p]), "checks", false);
    assert_eq!(a.code, 2);
    assert_eq!(a.stdout, "jin.toml:4:1  unknown key cmd  use command\nnext: use command\n");
}

#[test]
fn a_missing_program_is_could_not_finish_naming_what_to_install() {
    let a = seam_answer(&SeamError::NotAvailable { tool: "git".into() }, "checks", false);
    assert_eq!(a.code, 3);
    assert_eq!(a.stdout, "ccjin: checks cannot finish: git is not installed\nnext: install git\n");
}

#[test]
fn a_missing_program_json_names_the_tool() {
    let a = seam_answer(&SeamError::NotAvailable { tool: "git".into() }, "checks", true);
    assert_eq!(a.code, 3);
    assert_eq!(
        a.stdout,
        "{\"verb\":\"checks\",\"error\":\"not available\",\"tool\":\"git\",\"exit\":3,\"next\":\"install git\"}\n"
    );
}

#[test]
fn a_broken_run_is_five_and_says_run_again() {
    let a = seam_answer(&SeamError::Broke("git ls-files exited 128: fatal: bad index".into()), "checks", false);
    assert_eq!(a.code, 5);
    assert_eq!(
        a.stdout,
        "ccjin: checks cannot finish: git ls-files exited 128: fatal: bad index\n\
         next: the run broke: git ls-files exited 128: fatal: bad index; run again\n"
    );
}

#[test]
fn a_broken_run_json_carries_the_reason() {
    let a = seam_answer(&SeamError::Broke("git: timed out".into()), "status", true);
    assert_eq!(a.code, 5);
    assert_eq!(
        a.stdout,
        "{\"verb\":\"status\",\"error\":\"broken\",\"reason\":\"git: timed out\",\"exit\":5,\
         \"next\":\"the run broke: git: timed out; run again\"}\n"
    );
}

#[test]
fn a_commit_with_no_check_file_is_unproven_with_nothing_to_prove() {
    let e = SeamError::NoCheckFileAt("0a1b2c".into());
    let a = seam_answer(&e, "proven", false);
    assert_eq!(a.code, 6);
    assert_eq!(
        a.stdout,
        "ccjin: commit 0a1b2c has no jin.toml: nothing to prove\nnext: add a jin.toml, then: ccjin run\n"
    );
    let a = seam_answer(&e, "proven", true);
    assert_eq!(a.code, 6);
    assert_eq!(
        a.stdout,
        "{\"verb\":\"proven\",\"error\":\"no check file\",\"exit\":6,\"next\":\"add a jin.toml, then: ccjin run\"}\n"
    );
}

#[test]
fn nothing_to_reproduce_is_a_usage_exit_with_its_fix() {
    let e = SeamError::CannotReproduce {
        what: "no receipt 0123456789abcdef here".into(),
        fix: "ccjin show 0123456789abcdef".into(),
    };
    let a = seam_answer(&e, "reproduce", false);
    assert_eq!(a.code, 2);
    assert_eq!(a.stdout, "ccjin: no receipt 0123456789abcdef here\nnext: ccjin show 0123456789abcdef\n");
}

#[test]
fn no_proposal_is_a_usage_exit_saying_write_it_by_hand() {
    let e = SeamError::NoProposal("Cargo.toml:3:1  expected a table  fix the table".into());
    let a = seam_answer(&e, "init", false);
    assert_eq!(a.code, 2);
    assert_eq!(
        a.stdout,
        "ccjin: no jin.toml proposed: Cargo.toml:3:1  expected a table  fix the table\n\
         next: write jin.toml by hand\n"
    );
}

#[test]
fn a_left_out_path_is_a_usage_exit_whose_next_step_is_the_fix() {
    let e = SeamError::LeftOut {
        paths: vec![("a.txt".into(), vec!["b".into()]), ("b.txt".into(), vec!["b".into(), "c".into()])],
        fix: "git sparse-checkout add a.txt b.txt".into(),
    };
    for (json, expected) in [
        (false, "ccjin: this folder left out paths the selected checks take in, so a run without them would fail for the wrong reason: a.txt (b), b.txt (b, c)\nnext: git sparse-checkout add a.txt b.txt\n"),
        (true, "{\"verb\":\"run\",\"error\":\"not checked out\",\"paths\":[\"a.txt\",\"b.txt\"],\"checks_by_path\":{\"a.txt\":[\"b\"],\"b.txt\":[\"b\",\"c\"]},\"exit\":2,\"next\":\"git sparse-checkout add a.txt b.txt\"}\n"),
    ] {
        let a = seam_answer(&e, "run", json);
        assert_eq!(a.code, 2, "json={json}");
        assert_eq!(a.stdout, expected, "json={json}");
    }
}
