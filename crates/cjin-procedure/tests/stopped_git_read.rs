// codechi:test rit
mod stand_ins;
use stand_ins::Repo;

const STOPPED: &str =
    "a git read was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";
const TOLD: &str =
    "git cat-file --batch was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.";

fn failing(read: &'static str, error: &str) -> Repo {
    let mut repo = Repo::new();
    repo.git_fails.insert(read, error.into());
    repo
}

#[test]
fn a_git_read_that_fails_after_a_stop_gives_the_stop_error() {
    let mut level_move = Repo::new();
    level_move.edit("a/src.py", "2");
    level_move.prove("zut", None, false, false).1.unwrap();
    level_move.edit("a/test_two.py", "2+x");
    level_move.git_fails.insert("blobs", "git cat-file --batch: killed".into());
    let mut edited = failing("blobs", "git cat-file --batch: killed");
    edited.edit("a/test_one.py", "2");
    let mut tracked = failing("files", "git ls-files: killed");
    tracked.sparse = vec!["b/src.py".into()];
    let mut passed_on = failing("blobs", TOLD);
    passed_on.edit("a/test_one.py", "2");
    let rows = [
        ("scope file_states", failing("file_states", "git status: killed"), "zut", STOPPED),
        ("scope file_states_at", failing("file_states_at", "git ls-tree: killed"), "zut", STOPPED),
        ("scope left_out_files", failing("left_out_files", "git ls-files: killed"), "zut", STOPPED),
        ("tracked_files", tracked, "zut", STOPPED),
        ("declaration_edits", edited, "zut", STOPPED),
        ("declared_levels", level_move, "zit", STOPPED),
        ("a stop error from git is passed on", passed_on, "zut", TOLD),
    ];
    cjin_runner::request_stop();
    let wrong: Vec<String> = rows.into_iter().filter_map(|(site, repo, level, expected)| {
        let (report, proved) = repo.prove(level, None, false, false);
        let error = proved.err();
        (error.as_deref() != Some(expected)).then(|| format!("{site}: {error:?}; {}", report.text()))
    }).collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
