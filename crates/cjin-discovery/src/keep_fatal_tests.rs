// codechi:test zut
use crate::Refused;

#[test]
fn keep_fatal_keeps_the_first_stop_and_demotes_faults() {
    let named = "x\ntool fault: tool-missing; slower path: y";
    for (causes, fatal, faulted, messages) in [
        (vec!["bad root"], "1:bad root", vec![], vec!["a: bad root"]),
        (vec!["bad root", "1:compile"], "1:bad root", vec![], vec!["a: bad root", "b: 1:compile"]),
        (vec!["1:compile", named], "1:compile", vec![("b", named)], vec!["a: 1:compile"]),
        (vec![named, named], "4:x\ntool fault: tool-missing; slower path: y", vec![("b", named)], vec!["a: x\ntool fault: tool-missing; slower path: y"]),
        (vec!["1:compile", "1:link"], "1:compile", vec![], vec!["a: 1:compile", "b: 1:link"]),
        (vec![named, "bad root"], "1:bad root", vec![("a", named)], vec!["b: bad root"]),
        (vec![named, "bad root", "1:compile"], "1:bad root", vec![("a", named)], vec!["b: bad root", "c: 1:compile"]),
    ] {
        let mut refused = Refused::default();
        let mut held = Vec::new();
        for (source, cause) in ["a", "b", "c"].into_iter().zip(&causes) {
            let message = format!("{source}: {cause}");
            refused.keep_fatal(&mut held, source.into(), message.clone(), message, (*cause).into());
        }
        assert_eq!(refused.fatal.as_deref(), Some(fatal), "{causes:?}");
        assert_eq!(refused.faulted, faulted.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect::<Vec<_>>(), "{causes:?}");
        assert_eq!(refused.messages, messages, "{causes:?}");
        assert_eq!(refused.whole, messages, "{causes:?}");
    }
}
