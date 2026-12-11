use super::secret_spans;

/// The expected ranges, each written as the (start, end) bytes of the word.
type Spans = &'static [(usize, usize)];

#[test]
fn secret_spans_takes_out_each_secret_looking_run_and_keeps_the_rest() {
    let rows: [(&str, &str, Spans); 17] = [
        ("a lone github token", "ghp_16C7e42F292c6912E7710c838347Ae178B4a", &[(0, 40)]),
        ("a token in quotes and a comma", "\"ghp_16C7e42F292c6912E7710c838347Ae178B4a\",", &[(1, 41)]),
        ("a token after =", "OPENAI=sk-proj-abcdefgh12345678", &[(7, 31)]),
        ("a token after a lone colon", "KEY:ghp_16C7e42F292c6912E7710c838347Ae178B4a,", &[(4, 44)]),
        (
            "a long run inside one line of json",
            "{\"verb\":\"reproduce\",\"path\":\"validation/jin/unit/fa7096d2931044aa.json\"}",
            &[(28, 64)],
        ),
        (
            "each part of a jwt, its dots and full stop kept",
            "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxIn0.c2ln.",
            &[(0, 20), (21, 36), (37, 41)],
        ),
        ("a jwt after a name and =", "AUTH=eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxIn0.c2ln", &[(5, 25), (26, 41), (42, 46)]),
        ("a key after a name and =", "FOO=da39a3ee5e6b4b0d3255bfef95601890afd80709", &[(4, 44)]),
        ("a key and its == padding, no name", "da39a3ee5e6b4b0d3255bfef95601890afd80709==", &[(0, 42)]),
        ("a key with padding after a name", "FOO=da39a3ee5e6b4b0d3255bfef95601890afd80709==", &[(4, 46)]),
        (
            "a name that is itself a key",
            "da39a3ee5e6b4b0d3255bfef95601890afd80709=da39a3ee5e6b4b0d3255bfef95601890afd80709",
            &[(0, 81)],
        ),
        ("an empty name", "=da39a3ee5e6b4b0d3255bfef95601890afd80709", &[(0, 41)]),
        ("only the first = is cut at", "FOO==da39a3ee5e6b4b0d3255bfef95601890afd80709", &[(4, 45)]),
        ("a long run whose value is not a key", "ABCDEFGHIJKLMNOPQRSTUVWXYZ_ABCDE=short1", &[(0, 39)]),
        ("a short name and value", "FOO=abc123", &[]),
        ("a rust test path", "tests::auth::login_works", &[]),
        ("a source location", "src/a.rs:3", &[]),
    ];
    for (case, word, expected) in rows {
        let spans: Vec<(usize, usize)> = secret_spans(word).into_iter().map(|span| (span.start, span.end)).collect();
        assert_eq!(spans, expected, "{case}: {word}");
    }
}
