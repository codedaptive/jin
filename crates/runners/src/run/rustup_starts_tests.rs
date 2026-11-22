use super::rustup_starts::rustup_starts;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

#[test]
fn finds_the_command_rustup_runs() {
    let rows: Vec<(&str, &str, usize, Option<usize>)> = vec![
        ("plain form", "rustup run stable cargo test", 0, Some(3)),
        ("install option", "rustup run --install nightly cargo build", 0, Some(4)),
        ("rustup not first", "env rustup run 1.80.0 cargo test", 1, Some(4)),
        ("help", "rustup run -h", 0, None),
        ("option after the toolchain", "rustup run stable --install cargo", 0, None),
        ("other subcommand", "rustup update stable", 0, None),
        ("no command", "rustup run stable", 0, None),
        ("no toolchain", "rustup run", 0, None),
    ];
    for (case, run, at, expected) in rows {
        assert_eq!(rustup_starts(&words(run), at), expected, "{case}");
    }
}
