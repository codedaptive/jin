// codechi:test zut
use crate::{refused_caller_env, CallerEnv, CallerEnvValue, REFUSED_RECEIPT};

#[test]
fn refuses_names_holding_equals() {
    for (names, expected) in [
        (&[][..], None),
        (&["A"], None),
        (&["=config_digest"], Some("=config_digest")),
        (&["A=B"], Some("A=B")),
        (&["A", "B=C"], Some("B=C")),
    ] {
        let env: CallerEnv = names.iter().map(|&name| (String::from(name), CallerEnvValue::Unset)).collect();
        let refusal = refused_caller_env(&env);
        match expected {
            None => assert_eq!(refusal, None, "{names:?}"),
            Some(name) => assert!(refusal.as_ref().is_some_and(|why| why.starts_with(REFUSED_RECEIPT) && why.contains(name)),
                "{names:?}: {refusal:?}"),
        }
    }
}
