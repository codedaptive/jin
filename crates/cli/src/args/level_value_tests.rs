use super::level_value::level_value;
use super::UsageError;

fn strings(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| w.to_string()).collect()
}

fn missing(verb: &str) -> Result<String, UsageError> {
    Err(UsageError { what: "--level needs a value".to_string(), fix: format!("ccjin {verb} --level <label>") })
}

#[test]
fn spaced_form_takes_the_next_word_and_leaves_the_rest() {
    let rest = strings(&["fast", "unit"]);
    let mut iter = rest.iter();
    assert_eq!(level_value("--level", &mut iter, "run"), Ok("fast".to_string()));
    assert_eq!(iter.next().map(String::as_str), Some("unit"));
}

#[test]
fn equals_form_takes_its_own_value_and_leaves_the_next_word() {
    let rest = strings(&["unit"]);
    let mut iter = rest.iter();
    assert_eq!(level_value("--level=slow", &mut iter, "status"), Ok("slow".to_string()));
    assert_eq!(iter.next().map(String::as_str), Some("unit"));
}

#[test]
fn a_missing_or_empty_label_is_refused() {
    assert_eq!(level_value("--level", &mut strings(&[]).iter(), "run"), missing("run"));
    assert_eq!(level_value("--level=", &mut strings(&[]).iter(), "status"), missing("status"));
    assert_eq!(level_value("--level", &mut strings(&["--json"]).iter(), "run"), missing("run"));
}
