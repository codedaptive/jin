// codechi:test zut
use super::shown::shown;
use cjin_store::{History, Observations, SavedRun};
use store_memory::Memory;

#[test]
fn shown_answers_a_result_id_with_its_stored_output() {
    let db = Memory::default();
    let test = "rs:a/doc/lib::src/governor.rs - governor::Governor (line 13)";
    let output = "---- src/governor.rs - governor::Governor (line 13) stdout ----\nassertion `left == right` failed\n  left: 1\n right: 2\n";
    let saved = |outcome: &str, output: &str| db.save_run(&SavedRun {
        test, key: outcome, rows: &[], duration_ms: 1, platform: "p", outcome, output, caller: "test", group: None,
    }).unwrap();
    let failed = saved("fail", output);
    let unended = saved("error", "doctest ended without a newline");
    for (asked, expected) in [
        (Some(failed.as_str()), Ok(output.to_string())),
        (Some(unended.as_str()), Ok("doctest ended without a newline\n".to_string())),
        (Some("18f2c3a0b1c2d3e4-f04a-0"), Err("4:show knows no result 18f2c3a0b1c2d3e4-f04a-0.\ntool fault: usage; slower path: cjin show --help".to_string())),
        (None, Ok(String::new())),
    ] {
        assert_eq!(shown(&db, asked), expected, "{asked:?}");
    }

    let found = Memory::default();
    found.save_finding("slow", "p:a", &[], "p:a took 40 s").unwrap();
    found.save_finding("listing", "", &[], "crates/x\tk\tcargo metadata failed").unwrap();
    found.save_finding("listing", "", &[], "crates/y\tk\t").unwrap();
    assert_eq!(
        shown(&found, None),
        Ok("slow: p:a took 40 s\nlisting: the tests of crates/x could not be listed: cargo metadata failed\n".to_string())
    );
}
