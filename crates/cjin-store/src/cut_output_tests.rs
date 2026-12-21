use crate::cut_output;
use std::borrow::Cow;
use std::convert::Infallible;

fn skipped(text: &str) -> bool {
    cjin_rows::skip("error", || Ok::<_, Infallible>([text])).unwrap()
}

#[test]
fn cut_output_keeps_skip_candidates_before_the_tail() {
    let head = "a".repeat(32_768);
    let last = "\ntest result: ok. 0 passed; 0 failed; 1 ignored";
    let tail = format!("{}{last}", "b".repeat(32_768 - last.len()));
    for (line, expected) in [
        ("test result: ok. 1 passed; 0 failed; 1 ignored", false),
        ("the runner did not run exactly one test:   test result: 1 failed", false),
        ("note: the test was skipped when run", true),
        ("=== 1 skipped in 1s ===", true),
        ("the runner did not run exactly one test: 1 skipped", true),
    ] {
        let input = format!("{head}\n{line}\n{tail}");
        let cut = cut_output(&input);
        assert_eq!(cut, format!("{head}\n[jin: 1 characters cut]\n{line}\n{tail}"), "{line}");
        assert_eq!(skipped(&input), expected, "{line}");
        assert_eq!(skipped(&cut), expected, "{line}");
    }
}

#[test]
fn cut_output_does_not_turn_a_partial_word_into_ignored() {
    let result = "\ntest result: ok. 1 ignored";
    let head = "a".repeat(32_768 - result.len());
    let input = format!("{head}{result}x{}", "b".repeat(32_768));
    assert_eq!(cut_output(&input), input);
}

#[test]
fn cut_output_preserves_skip_across_both_boundaries() {
    for size in [65_536, 65_537, 200_000] {
        for line in ["\nthe test was skipped when run\n", "\ntest result: 1 ignored\n", "\n1 skipped in 1s\n"] {
            let half = line.len() / 2;
            for start in [0, 32_768 - half, size / 2 - half, size - 32_768 - half, size - line.len()] {
                let mut input = "a".repeat(size);
                input.replace_range(start..start + line.len(), line);
                assert_eq!(skipped(&cut_output(&input)), skipped(&input), "{size}/{start}/{line}");
            }
        }
    }
}

#[test]
fn cut_output_keeps_both_ends_by_character() {
    for (head, middle, tail, marker) in [
        ("a", String::new(), "b", ""),
        ("a", "x".into(), "b", "\n[jin: 1 characters cut]\n"),
        ("é", "é".repeat(4_464), "é", "\n[jin: 4464 characters cut]\n"),
    ] {
        let head = head.repeat(32_768);
        let tail = tail.repeat(32_768);
        let input = format!("{head}{middle}{tail}");
        let result = cut_output(&input);
        assert_eq!(matches!(result, Cow::Borrowed(_)), marker.is_empty(), "{marker:?}");
        assert_eq!(result, format!("{head}{marker}{tail}"));
    }
}
