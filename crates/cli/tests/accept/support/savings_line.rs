/// The numbers in tn's tokens-saved line (SPEC-savings, "The line", tagged [tensile]):
/// `[tensile] tokens saved ≈ N (P%) — this output ≈ X tok vs the raw output of K run(s) ≈ B tok (estimate).`
/// followed by the ask. Numbers carry thousands commas.
#[derive(Debug, PartialEq, Eq)]
pub struct SavingsLine {
    /// N, the tokens saved.
    pub n: u64,
    /// P, the percent saved.
    pub p: u64,
    /// X, the tokens of this output.
    pub x: u64,
    /// K, the runs counted.
    pub k: u64,
    /// B, the tokens of those runs' raw output.
    pub b: u64,
}

/// The literal text before each number, in order, and the text that ends the measured part of the line.
const PARTS: [&str; 5] = [
    "[tensile] tokens saved ≈ ",
    " (",
    "%) — this output ≈ ",
    " tok vs the raw output of ",
    " run(s) ≈ ",
];
const END: &str = " tok (estimate).";

impl SavingsLine {
    /// The numbers of `line` when it is the savings line; None otherwise. Text after "(estimate)." (the ask) is
    /// not read.
    pub fn parse(line: &str) -> Option<SavingsLine> {
        let mut rest = line;
        let mut numbers = [0u64; 5];
        for (number, part) in numbers.iter_mut().zip(PARTS) {
            rest = rest.strip_prefix(part)?;
            let digits = rest.find(|c: char| !(c.is_ascii_digit() || c == ',')).unwrap_or(rest.len());
            let text = &rest[..digits];
            if text.is_empty() || text.starts_with(',') || text.ends_with(',') {
                return None;
            }
            *number = text.replace(',', "").parse().ok()?;
            rest = &rest[digits..];
        }
        rest.starts_with(END).then_some(())?;
        let [n, p, x, k, b] = numbers;
        Some(SavingsLine { n, p, x, k, b })
    }
}
