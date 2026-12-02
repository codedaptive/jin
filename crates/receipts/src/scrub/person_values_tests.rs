use super::person_values;

struct Case {
    name: &'static str,
    user: Option<&'static str>,
    logname: Option<&'static str>,
    home: Option<&'static str>,
    username: Option<&'static str>,
    userprofile: Option<&'static str>,
    expected: &'static [&'static str],
}

const fn case(
    name: &'static str,
    [user, logname, home, username, userprofile]: [Option<&'static str>; 5],
    expected: &'static [&'static str],
) -> Case {
    Case { name, user, logname, home, username, userprofile, expected }
}

#[test]
fn person_values_reads_the_person_vars_in_order_skipping_and_merging() {
    let cases = [
        case("unix three set", [Some("ann"), Some("al"), Some("/home/ann"), None, None], &["ann", "al", "/home/ann"]),
        case("none set", [None, None, None, None, None], &[]),
        case("empty skipped", [Some(""), Some("al"), None, None, None], &["al"]),
        case("root home skipped", [Some("ann"), None, Some("/"), None, None], &["ann"]),
        case("logname as user once", [Some("ann"), Some("ann"), Some("/home/ann"), None, None], &["ann", "/home/ann"]),
        case("one char kept", [Some("a"), None, None, None, None], &["a"]),
        case("short username read", [None, None, None, Some("bob"), None], &["bob"]),
        case("short userprofile read", [None, None, None, None, Some(r"C:\u")], &[r"C:\u"]),
        case("username as user once", [Some("ann"), None, Some("/home/ann"), Some("ann"), None], &["ann", "/home/ann"]),
        case(
            "all five in order",
            [Some("ann"), Some("al"), Some("/home/ann"), Some("bo"), Some(r"C:\Users\bo")],
            &["ann", "al", "/home/ann", "bo", r"C:\Users\bo"],
        ),
    ];
    for c in cases {
        let lookup = |var: &str| {
            match var {
                "USER" => c.user,
                "LOGNAME" => c.logname,
                "HOME" => c.home,
                "USERNAME" => c.username,
                "USERPROFILE" => c.userprofile,
                _ => None,
            }
            .map(str::to_owned)
        };
        assert_eq!(person_values(lookup), c.expected, "{}", c.name);
    }
}
