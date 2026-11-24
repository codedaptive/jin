use crate::listed_entries::listed_entries;

#[test]
fn listing_drops_empty_and_whole_working_directory_entries() {
    assert_eq!(listed_entries("a/\0./\0b.log\0c/d/\0"), vec!["a/", "b.log", "c/d/"]);
    assert_eq!(listed_entries(""), Vec::<String>::new());
    assert_eq!(listed_entries(".\0"), Vec::<String>::new());
    assert_eq!(listed_entries("\0.\0./\0\0"), Vec::<String>::new());
}

#[test]
fn listing_preserves_order_and_entry_spelling() {
    assert_eq!(listed_entries("b\\dir\0a\0b/\0./x\0b\\dir"), vec!["b\\dir", "a", "b/", "./x", "b\\dir"]);
}
