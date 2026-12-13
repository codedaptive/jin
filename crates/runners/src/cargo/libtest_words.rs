const FLAGS: &[&str] = &[
    "--include-ignored", "--ignored", "--force-run-in-process", "--exclude-should-panic", "--test", "--bench",
    "--list", "--nocapture", "--no-capture", "-q", "--quiet", "--show-output", "--report-time", "--ensure-time",
    "--shuffle", "-h", "--help",
];
const WITH_VALUE: &[&str] = &["--logfile", "--test-threads", "--skip", "--color", "--format", "--shuffle-seed", "-Z"];

pub(crate) fn libtest_words(words: &[String]) -> Option<(Vec<String>, Vec<String>)> {
    let mut options = Vec::new();
    let mut names = Vec::new();
    let mut remaining = words.iter();
    while let Some(word) = remaining.next() {
        if !word.starts_with('-') {
            names.push(word.clone());
            continue;
        }
        options.push(word.clone());
        if WITH_VALUE.contains(&word.as_str()) {
            options.push(remaining.next()?.clone());
        } else if !FLAGS.contains(&word.as_str())
            && !word.starts_with("-Z")
            && !word.split_once('=').is_some_and(|(key, _)| WITH_VALUE.contains(&key))
        {
            return None;
        }
    }
    Some((options, names))
}
