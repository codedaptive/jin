use super::person_values;

struct Case {
    name: &'static str,
    user: Option<&'static str>,
    logname: Option<&'static str>,
    home: Option<&'static str>,
    expected: &'static [&'static str],
}

const fn case(
    name: &'static str,
    [user, logname, home]: [Option<&'static str>; 3],
    expected: &'static [&'static str],
) -> Case {
    Case { name, user, logname, home, expected }
}

#[test]
fn person_values_reads_user_logname_home_in_order_skipping_and_merging() {
    let cases = [
        case("all set", [Some("ann"), Some("al"), Some("/home/ann")], &["ann", "al", "/home/ann"]),
        case("none set", [None, None, None], &[]),
        case("empty skipped", [Some(""), Some("al"), None], &["al"]),
        case("root home skipped", [Some("ann"), None, Some("/")], &["ann"]),
        case("logname same as user once", [Some("ann"), Some("ann"), Some("/home/ann")], &["ann", "/home/ann"]),
        case("one char kept", [Some("a"), None, None], &["a"]),
    ];
    for c in cases {
        let lookup = |var: &str| {
            match var {
                "USER" => c.user,
                "LOGNAME" => c.logname,
                "HOME" => c.home,
                _ => None,
            }
            .map(str::to_owned)
        };
        assert_eq!(person_values(lookup), c.expected, "{}", c.name);
    }
}
