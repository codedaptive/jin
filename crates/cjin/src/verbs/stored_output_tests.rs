// codechi:test zut
use super::stored_output::stored_output;

#[test]
fn stored_output_finishes_only_an_unterminated_line() {
    let cut = "a".repeat(32_768) + "\n[jin: 7 characters cut]\n" + &"b".repeat(32_768);
    for (input, expected) in [
        ("", ""),
        ("a", "a\n"),
        ("a\n", "a\n"),
        ("a\nb", "a\nb\n"),
        (cut.as_str(), format!("{cut}\n").as_str()),
    ] {
        assert_eq!(stored_output(input.into()), expected, "{input:?}");
    }
}
