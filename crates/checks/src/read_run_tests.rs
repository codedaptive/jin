use toml::de::DeTable;

use crate::read_run::read_run;
use crate::value_error::ValueError;

fn read(text: &str) -> Result<Vec<String>, ValueError> {
    let doc = DeTable::parse(text).unwrap();
    read_run(doc.get_ref().get("run").unwrap(), text)
}

fn words(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

fn needs_shell(c: char, at: usize) -> ValueError {
    ValueError {
        at,
        what: format!("the command uses `{c}`, which needs a shell"),
        fix: "use sh -c '...'".to_string(),
    }
}

fn empty(at: usize) -> ValueError {
    ValueError { at, what: "the command is empty".to_string(), fix: "name the program to run".to_string() }
}

#[test]
fn a_string_is_split_into_words() {
    assert_eq!(read("run = \"cargo test -p store\""), Ok(words(&["cargo", "test", "-p", "store"])));
    assert_eq!(read("run = 'pytest \"search/my tests\"'"), Ok(words(&["pytest", "search/my tests"])));
}

#[test]
fn a_list_is_taken_as_written() {
    assert_eq!(read("run = [\"a b\", \"$x\", \"\"]"), Ok(words(&["a b", "$x", ""])));
}

#[test]
fn an_error_in_a_basic_string_points_at_its_character() {
    assert_eq!(read("run = \"ls *.rs\""), Err(needs_shell('*', 10)));
}

#[test]
fn an_error_in_a_literal_string_points_at_its_character() {
    assert_eq!(read("run = 'ls |x'"), Err(needs_shell('|', 10)));
}

#[test]
fn an_error_in_a_string_with_escapes_points_at_the_value_start() {
    assert_eq!(read("run = \"a\\tb *\""), Err(needs_shell('*', 6)));
}

#[test]
fn an_error_in_a_multi_line_string_points_at_the_value_start() {
    assert_eq!(read("run = \"\"\"ls *\"\"\""), Err(needs_shell('*', 6)));
}

#[test]
fn an_empty_string_or_list_is_an_empty_command() {
    assert_eq!(read("run = \"  \""), Err(empty(7)));
    assert_eq!(read("run = []"), Err(empty(6)));
}

#[test]
fn an_empty_first_word_in_a_list_is_an_error_at_that_word() {
    assert_eq!(read("run = [\"\", \"x\"]"), Err(empty(7)));
}

#[test]
fn a_list_with_an_item_that_is_not_a_string_is_an_error_at_the_item() {
    let expected = ValueError {
        at: 13,
        what: "an item of `run` is not a string".to_string(),
        fix: "write it in quotes".to_string(),
    };
    assert_eq!(read("run = [\"ls\", 3]"), Err(expected));
}

#[test]
fn a_value_that_is_neither_is_an_error_at_its_start() {
    let expected = ValueError {
        at: 6,
        what: "`run` is not a string or a list of strings".to_string(),
        fix: "write run = \"program args\" or run = [\"program\", \"args\"]".to_string(),
    };
    assert_eq!(read("run = 5"), Err(expected));
}
