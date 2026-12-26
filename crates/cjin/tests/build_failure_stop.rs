// codechi:test zit
#[path = "support/scratch_ting.rs"]
mod scratch_ting;
#[path = "json/throwaway_repo.rs"]
mod throwaway_repo;
#[path = "support/build_failure.rs"]
mod build_failure;
#[path = "support/interpreter.rs"]
mod interpreter;

use build_failure::BuildFailure;
use cjin_store::History;

#[test]
fn build_failure_finishes_the_call() {
    let mut failed = Vec::new();
    for case in ["invocation", "because", "closed"] {
        let row = std::panic::catch_unwind(|| {
            let fixture = BuildFailure::new();
            let output = fixture.run(false, &["--full", "--because", "repair the build"]);
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert_eq!(output.status.code(), Some(1), "{case}: {stdout}\n{stderr}");
            assert!(stdout.contains("Cargo build failed") && stdout.contains("fixture build failed"), "{case}: {stdout}\n{stderr}");
            let name = cjin_store_db::repo_folder_name(&fixture.id, cfg!(windows));
            let db = cjin_store_db::open_store(fixture.state.path(), name, &fixture.id, ccsrv_db::OpenMode::ReadOnly).unwrap();
            match case {
                "invocation" => {
                    let path = cjin_store_db::store_path(fixture.state.path(), name);
                    let conn = rusqlite::Connection::open(path).unwrap();
                    let count: i64 = conn.query_row("SELECT COUNT(*) FROM invocations WHERE kind = 'prove'", [], |row| row.get(0)).unwrap();
                    assert_eq!(count, 1, "{case}: {stdout}\n{}", fixture.diagnosis(&output));
                }
                "because" => assert!(db.findings().unwrap().contains(&("full run".into(), "repair the build".into())), "{case}: {stdout}\n{}", fixture.diagnosis(&output)),
                "closed" => assert!(db.unclosed_calls().unwrap().is_empty(), "{case}: {stdout}"),
                _ => unreachable!(),
            }
        });
        if row.is_err() { failed.push(case); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
