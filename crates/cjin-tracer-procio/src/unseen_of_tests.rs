// codechi:test zut
mod unseen_of {
    use procio::{Unseen, UnseenWhy::*};
    use std::collections::BTreeMap;

    #[test]
    fn copy_results_apply_only_to_matching_programs_in_order() {
        let tool = |why| Unseen { program: "/bin/tool".into(), why };
        let other = || Unseen { program: "/bin/other".into(), why: Protected };
        let failed = || Some(Err("copy denied".into()));
        let copied = || Some(Ok("hash".into()));
        for (input, copy, expected) in [
            (vec![tool(Protected)], failed(), vec![tool(CopyFailed("copy denied".into()))]),
            (vec![tool(NotInjected)], failed(), vec![tool(CopyFailed("copy denied".into()))]),
            (vec![tool(Protected)], copied(), vec![tool(Protected)]),
            (vec![tool(NotInjected)], copied(), vec![tool(Protected)]),
            (vec![tool(ReadLost)], failed(), vec![tool(ReadLost)]),
            (vec![tool(Protected)], None, vec![tool(Protected)]),
            (vec![tool(NotInjected), other()], failed(), vec![tool(CopyFailed("copy denied".into())), other()]),
        ] {
            let mut copies = BTreeMap::new();
            if let Some(result) = copy {
                copies.insert("/bin/tool".into(), result);
            }
            assert_eq!(crate::unseen_of::unseen_of(&input, &copies), expected, "{input:?} {copies:?}");
        }
    }
}
