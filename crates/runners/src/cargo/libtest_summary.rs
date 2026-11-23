/// The passed and failed counts of a colour-free libtest summary line,
/// `test result: FAILED. 3 passed; 1 failed; 2 ignored; 0 measured; 5 filtered out; finished in 0.00s`, here (3, 1);
/// None for any other line. Ignored, measured and filtered-out tests did not pass or fail, so they are not
/// counted. A count the line does not give is 0.
pub(crate) fn libtest_summary(line: &str) -> Option<(u64, u64)> {
    let counts = line.trim().strip_prefix("test result:")?;
    let words: Vec<&str> = counts.split_whitespace().collect();
    let count = |label: &str| {
        words
            .windows(2)
            .find(|pair| pair[1].trim_end_matches([';', ',', '.']) == label)
            .and_then(|pair| pair[0].parse::<u64>().ok())
            .unwrap_or(0)
    };
    Some((count("passed"), count("failed")))
}
