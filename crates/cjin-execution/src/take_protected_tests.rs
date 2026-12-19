// codechi:test zut
mod take_protected {
    #[test]
    fn removes_each_protected_entry_and_names_its_program_once() {
        let mut unseen = vec![
            "/usr/bin/ssh-keygen (cannot prepare traced copy: code signature has entitlements) (Protected)".to_owned(),
            "/usr/bin/xcrun (the signed copy did not load the tracer) (Protected)".to_owned(),
            "/opt/tool/bin/helper (NotInjected)".to_owned(),
            "/usr/bin/ssh-keygen (Protected)".to_owned(),
            "bin/sync (ReadLost)".to_owned(),
        ];
        let programs: Vec<_> = crate::take_protected(&mut unseen).into_iter().collect();
        assert_eq!(programs, ["/usr/bin/ssh-keygen", "/usr/bin/xcrun"]);
        assert_eq!(unseen, ["/opt/tool/bin/helper (NotInjected)", "bin/sync (ReadLost)"]);
    }
}
