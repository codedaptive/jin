use super::option_words::option_words;

const FLAGS: &[&str] = &["--yes", "-y"];
const VALUED: &[&str] = &["--package", "-p"];

#[test]
fn counts_the_words_an_option_takes() {
    let rows: Vec<(&str, Option<usize>)> = vec![
        ("--yes", Some(1)),
        ("-y", Some(1)),
        ("--package", Some(2)),
        ("-p", Some(2)),
        ("--package=vitest", Some(1)),
        ("--yes=true", None),
        ("--call", None),
        ("--call=vitest", None),
    ];
    for (option, expected) in rows {
        assert_eq!(option_words(option, FLAGS, VALUED), expected, "{option}");
    }
}
