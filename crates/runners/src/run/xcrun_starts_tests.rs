use super::xcrun_starts::xcrun_starts;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

#[test]
fn finds_the_tool_xcrun_runs() {
    let rows: Vec<(&str, &str, usize, Option<usize>)> = vec![
        ("plain form", "xcrun swift test", 0, Some(1)),
        ("sdk", "xcrun --sdk macosx swift test", 0, Some(3)),
        ("toolchain and flags", "xcrun --toolchain swift -v -n --run swift test", 0, Some(6)),
        ("short flags", "xcrun -l -k swift", 0, Some(3)),
        ("xcrun not first", "env xcrun swift test", 1, Some(2)),
        ("find prints a path", "xcrun --find swift", 0, None),
        ("short find", "xcrun --sdk macosx -f swift", 0, None),
        ("show option", "xcrun --show-sdk-path", 0, None),
        ("unknown option", "xcrun --wat swift", 0, None),
        ("no tool", "xcrun --sdk macosx", 0, None),
    ];
    for (case, run, at, expected) in rows {
        assert_eq!(xcrun_starts(&words(run), at), expected, "{case}");
    }
}
