// codechi:test zit
mod stand_ins;
use cjin_ting::{NotReady, TingError::NotReady as NotReadyError};
use stand_ins::{id, ran, Question::Fresh, Repo};

macro_rules! changed_first_cases {
    ($( $name:ident: ([$($edit:literal),+], [$($expected:literal),+]) ),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                let mut repo = Repo::new();
                $(repo.edit($edit, "2");)+
                repo.ting_fails = Some((Fresh, NotReadyError(NotReady::Missing)));
                repo.budget = Some(1);
                let (report, result) = repo.prove("zut", None, false, true);
                result.unwrap();
                let actual = ran(&report);
                assert_eq!(actual.len(), 1, "{}", report.text());
                assert!([$ (id($expected)),+].contains(&actual[0]), "ran {:?}; {}", actual, report.text());
            }
        )+
    };
}

changed_first_cases! {
    cross_zone: (["a/src.py", "b/test_b.py"], ["a/test_one.py", "a/test_three.py"]),
    in_zone: (["a/test_three.py"], ["a/test_three.py"]),
    changed_zone_before_full_only_zone: (["b/test_b.py"], ["b/test_b.py"]),
}
