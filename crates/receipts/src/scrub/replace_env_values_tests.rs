use super::replace_env_values;

struct Case {
    name: &'static str,
    env: &'static [&'static str],
    person: &'static [&'static str],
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
    Case { name, env, person, text, expected }
}

fn owned(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

#[test]
fn replace_env_values_takes_out_long_env_values_and_bounded_person_values() {
    let cases = [
        case("short person value as a word", &["a"], &["a"], "by a today", "by [env] today"),
        case("short person value between slashes", &["a"], &["a"], "x/a/y", "x/[env]/y"),
        case("short person value before a dash", &["a"], &["a"], "a-b", "[env]-b"),
        case("short person value inside words kept", &["a"], &["a"], "cat data", "cat data"),
        case("short person value next to underscore kept", &["ann"], &["ann"], "ann_x", "ann_x"),
        case("long env value inside a word", &["s3cr3tvalue"], &[], "xs3cr3tvaluey", "x[env]y"),
        case("short non-person env value kept", &["short"], &[], "a short one", "a short one"),
        case("longest wins", &["abcdefgh", "abcdefgh-ijkl"], &[], "x abcdefgh-ijkl y", "x [env] y"),
        case("person value host leaves the host marker", &["host"], &["host"], "[host] host", "[host] [env]"),
        case("person value env does not eat its own marker", &["env"], &["env"], "env env", "[env] [env]"),
        case("empty values ignored", &[""], &[""], "plain", "plain"),
        case("multibyte text kept", &["ann"], &["ann"], "é ann ü", "é [env] ü"),
    ];
    for c in cases {
        assert_eq!(replace_env_values(c.text, &owned(c.env), &owned(c.person)), c.expected, "{}", c.name);
    }
}
