// codechi:test zut
mod unseen_program {
    use crate::{Met::*, UnseenProgram};
    use procio::{Unseen, UnseenWhy::*};

    #[test]
    fn new_keeps_the_program_reason_and_where_met() {
        for (unseen, met, expected) in [
            (
                Unseen { program: "/usr/bin/codesign".into(), why: Protected },
                Building { workspace: "/w".into() },
                UnseenProgram {
                    program: "/usr/bin/codesign".into(), reason: Protected,
                    met: Building { workspace: "/w".into() },
                },
            ),
            (
                Unseen { program: "bin/sync".into(), why: ReadLost },
                Running { test: "p:test".into() },
                UnseenProgram {
                    program: "bin/sync".into(), reason: ReadLost,
                    met: Running { test: "p:test".into() },
                },
            ),
            (
                Unseen { program: "/My Tools/tool (v2)".into(), why: NotInjected },
                Listing { root: "sample".into() },
                UnseenProgram {
                    program: "/My Tools/tool (v2)".into(), reason: NotInjected,
                    met: Listing { root: "sample".into() },
                },
            ),
        ] {
            assert_eq!(UnseenProgram::new(&unseen, met), expected);
        }
    }
}
