//! Tests of `definition_with_numbers`: what does not change its bytes (order, duplicates, fields outside the definition)
//! and how words are kept apart.

use std::collections::BTreeMap;

use crate::definition_with_numbers::definition_with_numbers_parts_tests::{changed, words, Edit, TEST_BASE};
use crate::Cover;

#[test]
fn order_and_duplicates_of_paths_and_also_do_not_count() {
    let orders = [
        words(&["b", "a", "c"]),
        words(&["c", "b", "a"]),
        words(&["a", "c", "b", "a"]),
        words(&["c", "c", "a", "b", "b"]),
    ];
    let cover_expected = changed(|c| c.cover = Cover::Paths(words(&["a", "b", "c"])));
    let also_expected = changed(|c| c.also = words(&["a", "b", "c"]));
    for order in orders {
        let cover_order = order.clone();
        assert_eq!(changed(|c| c.cover = Cover::Paths(cover_order)), cover_expected, "cover {order:?}");
        let also_order = order.clone();
        assert_eq!(changed(|c| c.also = also_order), also_expected, "also {order:?}");
    }
}

#[test]
fn env_inserted_in_another_order_is_equal() {
    let mut forward = BTreeMap::new();
    forward.insert("A".to_string(), "1".to_string());
    forward.insert("B".to_string(), "2".to_string());
    let mut backward = BTreeMap::new();
    backward.insert("B".to_string(), "2".to_string());
    backward.insert("A".to_string(), "1".to_string());
    assert_eq!(changed(|c| c.env = forward), changed(|c| c.env = backward));
}

#[test]
fn fields_outside_the_definition_do_not_change_the_bytes() {
    let edits: Vec<(&str, Edit)> = vec![
        ("id", Box::new(|c| c.id = "other".to_string())),
        ("file", Box::new(|c| c.file = "sub/jin.toml".to_string())),
        ("line", Box::new(|c| c.line = 40)),
        ("col", Box::new(|c| c.col = 7)),
        ("tools", Box::new(|c| c.tools = words(&["cargo"]))),
        ("limit_secs", Box::new(|c| c.limit_secs = Some(60))),
        ("idle_secs", Box::new(|c| c.idle_secs = 30)),
        ("results", Box::new(|c| c.results = Some("out.xml".to_string()))),
        ("broken_when", Box::new(|c| c.broken_when = words(&["linker error"]))),
        ("ignore", Box::new(|c| c.ignore = words(&["Cargo.lock"]))),
        ("outside", Box::new(|c| c.outside = words(&["/usr/lib"]))),
        ("caller_env", Box::new(|c| c.caller_env = words(&["MODEL_DIR"]))),
        ("platforms", Box::new(|c| c.platforms = words(&["macos"]))),
        ("fresh", Box::new(|c| c.fresh = Some(true))),
        ("flaky_ok", Box::new(|c| c.flaky_ok = true)),
        ("parallel", Box::new(|c| c.parallel = true)),
    ];
    for (field, edit) in edits {
        assert_eq!(changed(edit), TEST_BASE.as_bytes(), "{field} changed the definition");
    }
}

#[test]
fn a_word_with_a_space_or_newline_cannot_read_as_two_words() {
    let one_word = String::from_utf8(changed(|c| c.run = words(&["a b"]))).unwrap();
    let two_words = String::from_utf8(changed(|c| c.run = words(&["a", "b"]))).unwrap();
    assert!(one_word.contains("\nrun 1 3:a b\n"), "{one_word:?}");
    assert!(two_words.contains("\nrun 2 1:a 1:b\n"), "{two_words:?}");
    assert_ne!(one_word, two_words);
    let newline = changed(|c| c.run = words(&["a\nb"]));
    assert_ne!(newline, two_words.as_bytes());
}
