// codechi:test zut
use super::init_ceiling::ceiling;

#[test]
fn counts_globs_across_questions() {
    assert_eq!(ceiling(&[("core".into(), vec![])]), 0);
    assert_eq!(ceiling(&[("core".into(), vec!["web".into()]), ("web".into(), vec!["core".into()])]), 2);
    assert_eq!(ceiling(&[("core".into(), vec!["web".into(), "lib/tests".into()])]), 1);
    assert_eq!(ceiling(&[("core".into(), vec!["a".repeat(16384), "b".repeat(16384)])]), 2);
}
