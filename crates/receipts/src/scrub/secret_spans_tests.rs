use super::secret_spans;

/// The expected ranges, each written as the (start, end) bytes of the word.
type Spans = &'static [(usize, usize)];

#[test]
fn secret_spans_takes_out_each_secret_looking_run_and_keeps_the_rest() {
    let rows: [(&str, &str, Spans); 9] = [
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
        ("a rust test path", "tests::auth::login_works", &[]),
        ("a source location", "src/a.rs:3", &[]),
    ];
    for (case, word, expected) in rows {
        let spans: Vec<(usize, usize)> = secret_spans(word).into_iter().map(|span| (span.start, span.end)).collect();
        assert_eq!(spans, expected, "{case}: {word}");
    }
}
