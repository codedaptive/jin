use super::*;

#[test]
fn choices() {
    let cached = ["a", "c", "b"].map(String::from);
    for (base, want) in [("b", Some("b")), ("d", Some("c")), ("0", None)] {
        assert_eq!(cache_choice(base, &cached, &|a, b| a < b).as_deref(), want);
    }
}
