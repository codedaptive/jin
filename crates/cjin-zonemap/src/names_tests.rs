// codechi:test zut
use super::names::names;

#[test]
fn names_shows_the_first_few_then_the_exact_count_left() {
    for (files, shown, expected) in [
        (&["c", "a", "b"][..], 3, "c, a, b"),
        (&["c", "a", "b", "e", "d"][..], 3, "c, a, b and 2 more"),
        (&[][..], 3, ""),
    ] {
        let files: Vec<String> = files.iter().map(|f| f.to_string()).collect();
        assert_eq!(names(&files, shown), expected);
    }
}
