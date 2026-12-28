// codechi:test zit
mod stand_ins;
use stand_ins::Repo;

fn failed_build_in_the_next_plan(source: &str, kept: bool) {
    let mut repo = Repo::new();
    repo.roots.clear();
    if !kept {
        repo.cargo_roots.clear();
        repo.swift_roots = vec!["a".into()];
    }
    repo.reaches.insert("a/src.py".into(), vec!["a/Loose.swift".into()]);
    repo.edit("a/Loose.swift", "1");
    repo.base.insert("a/Loose.swift".into(), "1".into());
    repo.broken.push(format!("1:{source}"));
    repo.edit("a/src.py", "2");
    let (report, result) = repo.prove("zut", Some("a"), false, false);
    assert!(matches!(&result, Err(cjin_runner::RunFault::Failed(text)) if text.starts_with("1:")),
        "{source}: {result:?} {}", report.text());
    let (plan, result) = repo.prove("zut", Some("a"), true, false);
    result.unwrap();
    let text = plan.text();
    assert_eq!(plan.exit, 0, "{source}: {text}");
    if kept {
        assert!(text.contains("the last listing of rs:a"), "{source}: {text}");
    } else {
        assert!(text.contains("not yet known"), "{source}: {text}");
        assert!(!text.contains("the last listing of sw:"), "{source}: {text}");
    }
}

macro_rules! failed_build_rows {
    ($($name:ident: ($source:expr, $kept:expr)),* $(,)?) => {
        $(#[test] fn $name() { failed_build_in_the_next_plan($source, $kept); })*
    };
}

failed_build_rows! {
    cargo_build_fails: ("rs:a", true),
    swift_build_fails: ("sw:a/Loose.swift", false),
}
