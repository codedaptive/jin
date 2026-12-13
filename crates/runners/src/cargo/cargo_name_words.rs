const FLAGS: &[&str] = &[
    "--lib", "--bins", "--tests", "--examples", "--benches", "--all-targets", "--doc", "--no-run", "--no-fail-fast",
    "--release", "-r", "--all-features", "--no-default-features", "--frozen", "--locked", "--offline", "-q", "--quiet",
    "-v", "--verbose", "-vv", "--ignore-rust-version", "--unit-graph", "--future-incompat-report", "--keep-going",
    "--workspace", "--all", "--timings", "-h", "--help",
];
const WITH_VALUE: &[&str] = &[
    "-p", "--package", "--exclude", "--bin", "--test", "--example", "--bench", "-j", "--jobs", "-F", "--features",
    "--target", "--target-dir", "--manifest-path", "--profile", "--color", "--message-format", "--config", "-Z",
    "--lockfile-path", "--artifact-dir",
];

pub(crate) fn cargo_name_words(words: &[String], cargo_at: usize) -> Option<Vec<usize>> {
    let mut remaining = words.iter().enumerate().skip(cargo_at + 1);
    let (_, command) = remaining.find(|(_, word)| !word.starts_with('+'))?;
    if command == "nextest" {
        remaining.next()?;
    }
    let mut names = Vec::new();
    while let Some((index, word)) = remaining.next() {
        if !word.starts_with('-') {
            names.push(index);
        } else if WITH_VALUE.contains(&word.as_str()) {
            remaining.next()?;
        } else if !known_option(word) {
            return None;
        }
    }
    Some(names)
}

fn known_option(word: &str) -> bool {
    let key = word.split_once('=').map_or(word, |(key, _)| key);
    FLAGS.contains(&key) || WITH_VALUE.contains(&key) || ["-p", "-j", "-F", "-Z"].iter().any(|prefix| key.starts_with(prefix))
}
