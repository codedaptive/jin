use super::layout::{GITIGNORE, GITIGNORE_TEXT, INDEX_FILE, LOCK_FILE, LOGS, MARKS, RECEIPTS, RESULTS, STORE_DIR, TMP};

#[test]
fn the_store_is_dot_tensile_and_ignores_everything_in_it() {
    assert_eq!(STORE_DIR, ".tensile");
    assert_eq!(GITIGNORE, ".gitignore");
    assert_eq!(GITIGNORE_TEXT, "*\n");
}

#[test]
fn the_store_parts_have_the_names_the_plan_gives() {
    assert_eq!([TMP, RECEIPTS, LOGS, RESULTS, MARKS], ["tmp", "receipts", "logs", "results", "marks"]);
    assert_eq!(INDEX_FILE, "index.json");
    assert_eq!(LOCK_FILE, "lock");
}
