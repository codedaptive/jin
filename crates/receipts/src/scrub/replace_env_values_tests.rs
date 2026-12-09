use super::replace_env_values;

struct Case {
    name: &'static str,
    env: &'static [&'static str],
    person: &'static [&'static str],
    host: &'static str,
    text: &'static str,
    expected: &'static str,
}

const fn case(
    name: &'static str,
    env: &'static [&'static str],
    person: &'static [&'static str],
    text: &'static str,
    expected: &'static str,
) -> Case {
    hosted(name, env, person, "", text, expected)
}

const fn hosted(
    name: &'static str,
    env: &'static [&'static str],
    person: &'static [&'static str],
    host: &'static str,
    text: &'static str,
    expected: &'static str,
) -> Case {
    Case { name, env, person, host, text, expected }
}

fn owned(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

#[test]
fn replace_env_values_takes_out_values_and_the_host() {
    let cases = [
        case("short person value as a word", &["a"], &["a"], "by a today", "by [env] today"),
        case("short person value between slashes", &["a"], &["a"], "x/a/y", "x/[env]/y"),
        case("short person value before a dash", &["a"], &["a"], "a-b", "[env]-b"),
        case("short person value inside words kept", &["a"], &["a"], "cat data", "cat data"),
        case("short person value next to underscore kept", &["ann"], &["ann"], "ann_x", "ann_x"),
        case("long env value inside a word", &["s3cr3tvalue"], &[], "xs3cr3tvaluey", "x[env]y"),
        case("short non-person env value kept", &["short"], &[], "a short one", "a short one"),
        case("longest wins", &["abcdefgh", "abcdefgh-ijkl"], &[], "x abcdefgh-ijkl y", "x [env] y"),
        case("person value env does not eat its own marker", &["env"], &["env"], "env env", "[env] [env]"),
        case("empty values ignored", &[""], &[""], "plain", "plain"),
        case("multibyte text kept", &["ann"], &["ann"], "é ann ü", "é [env] ü"),
        case(
            "person home and env path with a space",
            &["/Users/John Smith", "/opt/build tools"],
            &["/Users/John Smith"],
            "at /Users/John Smith/x and /opt/build tools/bin",
            "at [path]/x and [path]/bin",
        ),
        case(
            "person drive profile with a space",
            &["C:\\Users\\John Smith"],
            &["C:\\Users\\John Smith"],
            "C:\\Users\\John Smith\\a.txt failed",
            "[path]\\a.txt failed",
        ),
        case("person tilde value", &["~/home dir"], &["~/home dir"], "in ~/home dir today", "in [path] today"),
        case(
            "person name inside a path",
            &["John Smith"],
            &["John Smith"],
            "D:\\work\\John Smith\\x",
            "D:\\work\\[env]\\x",
        ),
        case("slash then a space is not a path", &["/ abcdefgh"], &[], "x / abcdefgh y", "x [env] y"),
        hosted("host holding the name", &["bob"], &["bob"], "bob-mbp", "on bob-mbp by bob", "on [host] by [env]"),
        hosted("host equal to a person value", &["bob"], &["bob"], "bob", "by bob", "by [host]"),
        hosted("short host only as a word", &[], &[], "dev", "device dev", "device [host]"),
        hosted("long host inside a word", &[], &[], "buildbox-7", "xbuildbox-7y", "x[host]y"),
        hosted("host env keeps the env marker", &["s3cr3tvalue"], &[], "env", "s3cr3tvalue on env", "[env] on [host]"),
        hosted("value overlapping the host's tail", &["mbp-laptop-x"], &[], "bob-mbp", "bob-mbp-laptop-x", "[host]"),
        case("overlapping values", &["John Smith", "Smith Jones"], &[], "John Smith Jones", "[env]"),
        case("equal-length overlap", &["abcdefgh", "efghijkl"], &[], "x abcdefghijkl y", "x [env] y"),
        case("path value first", &["/Users/ann", "ann/notes1"], &[], "see /Users/ann/notes1 now", "see [path] now"),
        case("touching values stay apart", &["abcdefgh", "ijklmnop"], &[], "abcdefghijklmnop", "[env][env]"),
    ];
    for c in cases {
        assert_eq!(replace_env_values(c.text, &owned(c.env), &owned(c.person), c.host), c.expected, "{}", c.name);
    }
}
