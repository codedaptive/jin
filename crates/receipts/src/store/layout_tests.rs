use super::layout::{
    DIGESTS, GITIGNORE, GITIGNORE_TEXT, HOLDERS, INDEX_FILE, LOCK_FILE, LOGS, MARKS, MOVED_RESULTS, QUEUE, RECEIPTS,
    RESULTS, STORE_DIR, TMP_DIR,
};

#[test]
fn the_store_is_dot_jin_and_ignores_everything_in_it() {
    assert_eq!(STORE_DIR, ".jin");
    assert_eq!(GITIGNORE, ".gitignore");
    assert_eq!(GITIGNORE_TEXT, "*\n");
}

#[test]
fn the_store_parts_have_the_names_the_plan_gives() {
    assert_eq!(
        [TMP_DIR, RECEIPTS, LOGS, RESULTS, DIGESTS, MARKS, MOVED_RESULTS, QUEUE, HOLDERS],
        ["tmp", "receipts", "logs", "results", "digests", "marks", "moved-results", "queue", "holders"]
    );
    assert_eq!(INDEX_FILE, "index.json");
    assert_eq!(LOCK_FILE, "lock");
}
