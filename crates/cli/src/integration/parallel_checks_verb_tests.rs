#[cfg(unix)]
use std::time::Duration;

#[cfg(unix)]
use super::run_verb_support_tests::invoke;
#[cfg(unix)]
use super::scratch_repo::Scratch;
#[cfg(unix)]
use super::shell_words::shell_words;

#[cfg(unix)]
#[test]
fn parallel_checks_run_at_once_in_one_folder() {
    let repo = Scratch::repo();
    let home = Scratch::new();
    let markers = Scratch::new();
    let mut checks = String::new();
    for (id, other) in [("alpha", "beta"), ("beta", "alpha")] {
        let own = markers.0.join(id).to_string_lossy().replace('\'', "'\\''");
        let peer = markers.0.join(other).to_string_lossy().replace('\'', "'\\''");
        let script = format!(
            ": > '{own}'; i=0; while [ \"$i\" -lt 200 ]; do \
             [ -f '{peer}' ] && exit 0; sleep 0.1; i=$((i+1)); done; exit 1"
        );
        checks.push_str(&format!(
            "[[check]]\nid = \"{id}\"\nkind = \"command\"\nparallel = true\n\
             covers = [\"src/a.txt\"]\nrun = {:?}\n",
            shell_words(&script, "exit /b 1")
        ));
    }
    repo.write("jin.toml", &checks);
    repo.write("src/a.txt", "covered\n");
    repo.write(".gitignore", "/.jin/\n");
    repo.commit("parallel checks fixture");

    let held = receipts::acquire_lock(
        &receipts::open_store(&repo.0).unwrap().lock_path(), Duration::from_secs(60), &mut |_| {},
    ).unwrap();
    let results = std::thread::scope(|scope| {
        let (sender, receiver) = std::sync::mpsc::channel();
        for id in ["alpha", "beta"] {
            let sender = sender.clone();
            let repo = &repo;
            let home = &home;
            scope.spawn(move || {
                let _ = sender.send((id, invoke(repo, home, &["run", id])));
            });
        }
        drop(sender);
        let first = receiver.recv_timeout(Duration::from_secs(30));
        let second = if first.is_ok() {
            receiver.recv_timeout(Duration::from_secs(30))
        } else {
            Err(std::sync::mpsc::RecvTimeoutError::Timeout)
        };
        drop(held);
        [first, second]
    });
    for result in results {
        let (id, (code, out, err)) = result.expect("parallel check waited for the folder lock");
        assert_eq!(code, 0, "{id}: {out} {err}");
        let files = std::fs::read_dir(repo.0.join("validation/jin").join(id)).unwrap();
        assert!(files.map(|entry| entry.unwrap().path()).any(|path| path.extension().is_some_and(|ext| ext == "json")), "{id}: {out} {err}");
    }
}
