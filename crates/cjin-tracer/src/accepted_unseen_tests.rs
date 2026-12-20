// codechi:test zut
mod accepted_unseen {
    use procio::{Unseen, UnseenWhy::*};
    use std::path::Path;

    #[test]
    fn accepts_only_protected_utilities() {
        for (program, why, expected) in [
            ("/usr/bin/true", Protected, Some("/usr/bin/true")),
            ("/bin/ps", Protected, Some("/bin/ps")),
            ("/usr/bin/true", NotInjected, None),
            ("/usr/bin/true", ReadLost, None),
            ("/usr/bin/true", CopyFailed("cannot prepare traced copy: code signature has entitlements".into()), None),
            ("/usr/bin/ssh-keygen", Protected, None),
            ("/usr/bin/true", TraceForbidden, None),
        ] {
            let entry = Unseen { program: program.into(), why };
            assert_eq!(crate::accepted_unseen(&entry), expected.map(Path::new), "{entry:?}");
        }
    }
}
