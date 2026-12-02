use super::skip_space::skip_space;

#[test]
fn skips_spaces_tabs_and_line_ends() {
    assert_eq!(skip_space("a \t\r\nb", 1), 5);
}

#[test]
fn stays_put_on_a_non_space() {
    assert_eq!(skip_space("ab", 1), 1);
}

#[test]
fn gives_the_end_when_only_space_is_left() {
    assert_eq!(skip_space("a  ", 1), 3);
    assert_eq!(skip_space("a", 1), 1);
}
