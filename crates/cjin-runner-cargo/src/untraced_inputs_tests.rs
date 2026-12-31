// codechi:test zut
use std::collections::BTreeSet;
use cjin_rows::{Row, WT};

#[test]
fn unreadable_dep_info_is_inputs_not_known() {
    let dir = tempfile::tempdir().unwrap();
    let image = dir.path().join("program");
    std::fs::create_dir(image.with_extension("d")).unwrap();
    let tracked = BTreeSet::from(["folder/one".to_string(), "folder/two".to_string()]);
    crate::call_store::fixture::with_tracked_reads(Ok(None), &tracked, &[], |cargo| {
        let mut gaps = BTreeSet::new();
        let result = cargo.untraced_inputs(&image, dir.path(), dir.path(), true, &mut gaps);
        assert!(result.is_ok(), "{result:?}");
        let rows = result.unwrap();
        for name in &tracked {
            assert!(rows.contains(&Row::new(WT, name.as_str(), "fixed-hash")), "{rows:?}");
        }
        assert_eq!(gaps.len(), 1, "{gaps:?}");
        let note = gaps.first().unwrap();
        assert!(note.contains("(inputs not known)"), "{note}");
        assert!(note.contains(&image.display().to_string()), "{note}");
    });
}

#[test]
fn missing_dep_info_propagates_outside_home_fault() {
    const CHILD: &str = "JIN_MISSING_DEP_INFO_OUTSIDE_HOME_CHILD";
    if std::env::var_os(CHILD).is_none() {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", std::thread::current().name().unwrap(), "--nocapture"])
            .env(CHILD, "1")
            .env_remove(cjin_cases::home_var(cfg!(windows)))
            .output().unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{stdout}\n{stderr}");
        assert!(stdout.contains("1 passed;"), "{stdout}\n{stderr}");
        return;
    }

    assert!(std::env::var_os(cjin_cases::home_var(cfg!(windows))).is_none());
    let dir = tempfile::tempdir().unwrap();
    let image = dir.path().join("program");
    let config = cjin_cases::JinConfig { outside: vec!["~/x".into()], ..Default::default() };
    crate::call_store::fixture::with_reads(Ok(None), |fixture| {
        let cargo = crate::Cargo::new(cjin_execution::Execution { config: &config, ..fixture.ctx });
        let result = cargo.untraced_inputs(&image, dir.path(), dir.path(), true, &mut BTreeSet::new());
        let Err(cjin_runner::StepFault::Tool(met)) = result else { panic!("expected tool fault: {result:?}") };
        assert_eq!((met.fault, met.cause), cjin_cases::ToolFault::no_home("~/x"));
    });
}
