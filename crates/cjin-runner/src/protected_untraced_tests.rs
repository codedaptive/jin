// codechi:test zut
mod protected_untraced {
    #[test]
    fn names_each_program_once_in_order() {
        let a = "/usr/bin/ssh-keygen";
        let b = "/usr/bin/xcrun";
        assert_eq!(crate::protected_untraced([]), None);
        for (programs, expected) in [(&[a][..], &[a][..]), (&[b, a, b], &[a, b])] {
            let line = crate::protected_untraced(programs.iter().copied()).unwrap();
            assert!(line.contains("not observed"), "{line}");
            assert!(!line.contains('\n'), "{line}");
            assert!(line.contains(&expected.join(", ")), "{line}");
            for name in expected {
                assert_eq!(line.matches(*name).count(), 1, "{line}");
            }
        }
    }
}
