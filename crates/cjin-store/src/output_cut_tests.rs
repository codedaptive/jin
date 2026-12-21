use crate::{cut_output, output_cut};

#[test]
fn output_cut_recognizes_only_centered_cut_counts() {
    for (length, expected) in [(65_536, None), (65_537, Some(1)), (70_000, Some(4464)), (165_536, Some(100_000))] {
        assert_eq!(output_cut(&cut_output(&"é".repeat(length))), expected, "{length}");
    }
    for (left, count, right) in [
        (0, "1", 0),
        (32_767, "1", 32_769),
        (32_768, "1", 32_767),
        (32_768, "many", 32_768),
        (32_768, "0", 32_768),
        (32_768, "01", 32_768),
        (32_768, "+1", 32_768),
    ] {
        let text = format!("{}\n[jin: {count} characters cut]\n{}", "a".repeat(left), "b".repeat(right));
        assert_eq!(output_cut(&text), None, "{left}/{count}/{right}");
    }
}
