// codechi:test zut
use super::libtest_args;

#[test]
fn selects_only_requested_names_in_one_list() {
    let all: Vec<_> = (0..250).map(|i| format!("{}::t{i}", ["b", "a::y", "a::x"][i % 3])).collect();
    let names: Vec<_> = all.iter().map(String::as_str).collect();
    let listed: Vec<_> = all.iter().map(|name| (name.clone(), false)).collect();
    let mut exact = names.clone();
    exact.extend(["--exact", "--include-ignored"]);
    let extra = |name: &str, ignored: bool| {
        let mut more = listed.clone();
        more.push((name.to_owned(), ignored));
        Some(more)
    };
    let mut asked_ignored = listed.clone();
    asked_ignored[0].1 = true;
    for (case, asked, listed, expected) in [
        ("complete", &names[..], Some(listed.clone()), vec!["a::x::", "a::y::", "b::"]),
        ("sibling", &names, extra("a::x::other", false), exact.clone()),
        ("nested", &names, extra("a::x::deep::t", false), exact.clone()),
        ("substring", &names, extra("c::a::x::t", false), exact.clone()),
        ("small", &names[..3], Some(listed[..3].to_vec()), vec!["b::t0", "a::y::t1", "a::x::t2", "--exact", "--include-ignored"]),
        ("ignored unpicked", &names, extra("a::x::skip", true), vec!["a::x::", "a::y::", "b::"]),
        ("ignored picked", &names, Some(asked_ignored), exact.clone()),
        ("unlisted", &names, None, exact),
    ] {
        let args = libtest_args(asked, listed.as_deref());
        assert_eq!(args, expected, "{case}");
        if case == "complete" {
            assert!(args.len() <= 100);
        }
    }
}
