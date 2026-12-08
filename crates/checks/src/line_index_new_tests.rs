use crate::line_index::LineIndex;

#[test]
fn new_starts_a_line_at_zero_and_after_each_newline() {
    let rows: [(&str, Vec<usize>); 5] = [
        ("", vec![0]),
        ("abc", vec![0]),
        ("abc\n", vec![0, 4]),
        ("a\nbc\n\nd", vec![0, 2, 5, 6]),
        ("é\nx", vec![0, 3]),
    ];
    for (text, starts) in rows {
        assert_eq!(LineIndex::new(text).starts, starts, "{text:?}");
    }
}
