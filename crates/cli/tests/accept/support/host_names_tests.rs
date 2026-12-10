use super::host_names;

/// What running `hostname` gave, as `host_names` takes it.
type Ran = Result<(bool, Vec<u8>), String>;
/// The names expected, or the words the error must contain.
type Want = Result<Vec<&'static str>, Vec<&'static str>>;

#[test]
fn host_names_reads_or_names_hostname() {
    let cases: Vec<(&str, Ran, Want)> = vec![
        (
            "could not start",
            Err("no such executable".into()),
            Err(vec!["hostname", "could not start", "no such executable"]),
        ),
        ("nonzero with output", Ok((false, b"buildbox\n".to_vec())), Err(vec!["hostname", "exited non-zero"])),
        ("nonzero without output", Ok((false, vec![])), Err(vec!["hostname", "exited non-zero"])),
        ("empty output", Ok((true, vec![])), Err(vec!["hostname", "printed nothing"])),
        ("whitespace output", Ok((true, b"\n  ".to_vec())), Err(vec!["hostname", "printed nothing"])),
        ("full and first label", Ok((true, b"build-mac.local\n".to_vec())), Ok(vec!["build-mac.local", "build-mac"])),
        ("single label", Ok((true, b"buildbox\n".to_vec())), Ok(vec!["buildbox"])),
        ("short first label", Ok((true, b"ab.example.com\n".to_vec())), Ok(vec!["ab.example.com"])),
        ("entirely short", Ok((true, b"ab\n".to_vec())), Ok(vec![])),
        ("three character name", Ok((true, b"abc\n".to_vec())), Ok(vec!["abc"])),
        ("trim both ends", Ok((true, b"  server.example.com \n".to_vec())), Ok(vec!["server.example.com", "server"])),
        ("short unicode name", Ok((true, "éé\n".as_bytes().to_vec())), Ok(vec![])),
        ("three unicode characters", Ok((true, "ééé\n".as_bytes().to_vec())), Ok(vec!["ééé"])),
        ("short unicode label", Ok((true, "éé.example\n".as_bytes().to_vec())), Ok(vec!["éé.example"])),
    ];

    for (name, ran, expected) in cases {
        match (host_names(ran), expected) {
            (Ok(actual), Ok(expected)) => {
                let expected: Vec<String> = expected.into_iter().map(str::to_owned).collect();
                assert_eq!(actual, expected, "{name}");
            }
            (Err(actual), Err(tokens)) => {
                for token in tokens {
                    assert!(actual.contains(token), "{name}: {actual:?} does not contain {token:?}");
                }
            }
            (actual, expected) => panic!("{name}: got {actual:?}, expected {expected:?}"),
        }
    }
}
