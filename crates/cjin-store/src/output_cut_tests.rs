use crate::{cut_output, output_cut};

#[test]
fn output_cut_recognizes_counts_after_the_head() {
    for (length, expected) in [
        (5, None),
        (65_536, None),
        (65_537, Some(1)),
        (70_000, Some(4464)),
        (165_536, Some(100_000)),
        (200_000, Some(134_464)),
    ] {
        assert_eq!(output_cut(&cut_output(&"é".repeat(length))), expected, "{length}");
    }
    assert_eq!(output_cut(&"a".repeat(200_000)), None);
    for (left, count, right, expected) in [
        (0, "1", 0, None),
        (32_767, "1", 32_769, None),
        (32_768, "1", 32_767, None),
        (32_768, "1", 32_769, None),
        (32_768, "2", 0, None),
        (32_768, "many", 32_768, None),
        (32_768, "0", 32_768, Some(0)),
        (32_768, "01", 32_768, None),
        (32_768, "+1", 32_768, None),
    ] {
        let text = format!("{}\n[jin: {count} characters cut]\n{}", "a".repeat(left), "b".repeat(right));
        assert_eq!(output_cut(&text), expected, "{left}/{count}/{right}");
    }
}
