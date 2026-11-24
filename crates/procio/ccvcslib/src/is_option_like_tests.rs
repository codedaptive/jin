use crate::is_option_like::is_option_like;

#[test]
fn unit_a_only_names_starting_with_dash_are_option_like() {
    for name in ["-", "-h", "--output=/tmp/x", "-é"] {
        assert!(is_option_like(name), "{name:?}");
    }
    for name in ["", "HEAD", "branch-name", " -h", "é-h"] {
        assert!(!is_option_like(name), "{name:?}");
    }
}
