// codechi:test zut
use crate::kept_clause::kept_clause;

#[test]
fn kept_clause_says_whether_what_finished_is_saved() {
    for (kept, expected) in [(true, "What finished is saved."), (false, "What finished is not kept.")] {
        assert_eq!(kept_clause(kept), expected, "{kept}");
    }
}
