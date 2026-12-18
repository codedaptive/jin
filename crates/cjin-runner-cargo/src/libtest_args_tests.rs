// codechi:test zut
use super::libtest_args;

#[test]
fn selects_only_requested_names_in_one_list() {
    let all: Vec<_> = (0..250).map(|i| format!("{}::t{i}", ["b", "a::y", "a::x"][i % 3])).collect();
    let names: Vec<_> = all.iter().map(String::as_str).collect();
    let mut exact = names.clone();
    exact.push("--exact");
    let extra = |name: &str| {
        let mut listed = all.clone();
        listed.push(name.to_owned());
        Some(listed)
    };
    for (case, asked, listed, expected) in [
        ("complete", &names[..], Some(all.clone()), vec!["a::x::", "a::y::", "b::"]),
        ("sibling", &names, extra("a::x::other"), exact.clone()),
        ("nested", &names, extra("a::x::deep::t"), exact.clone()),
        ("substring", &names, extra("c::a::x::t"), exact.clone()),
        ("small", &names[..3], Some(all[..3].to_vec()), vec!["b::t0", "a::y::t1", "a::x::t2", "--exact"]),
        ("unlisted", &names, None, exact),
    ] {
        let args = libtest_args(asked, listed.as_deref());
        assert_eq!(args, expected, "{case}");
        if case == "complete" {
            assert!(args.len() <= 100);
        }
    }
}
