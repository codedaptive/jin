//! Run real pytest imports through discovery, recording, planning and both output formats.
use super::*;

#[test]
fn python_depth_warns_once_at_four_links_and_is_quiet_at_three() {
    let fixture = Fixture::new();
    let repo = fixture.0.join("repo");
    // Reuse only the local history. The fixture has its own checkout and index and creates no commit.
    let git = |args: &[&str], cwd: &std::path::Path| {
        let out = Command::new("git").args(args).current_dir(cwd).output().unwrap();
        assert!(out.status.success(), "{out:?}");
    };
    let top = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap();
    git(&["clone", "--local", "--shared", "--no-checkout", ".", repo.to_str().unwrap()], top);
    let binary = std::env::var_os("CJIN_BIN").unwrap_or_else(|| env!("CARGO_BIN_EXE_cjin").into());
    let run = |args: &[&str]| {
        let out = Command::new(&binary)
            .current_dir(&repo)
            .env("CJIN_CONFIG", fixture.0.join("jin.toml"))
            .env("CJIN_STATE_DIR", fixture.0.join("state"))
            .arg("prove")
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    run(&["--record"]);
    fixture.config("[[runner]]\nname='p'\nkind='pytest'\nroots=['sample']");
    let sample = repo.join("sample");
    fs::create_dir(&sample).unwrap();
    for (name, body) in [
        ("test_t", "import a\ndef test_one(): pass\ndef test_two(): pass"),
        ("test_short", "import b\ndef test_three(): pass"),
        ("a", "import b"),
        ("b", "import c"),
        ("c", "import d"),
        ("d", "number = 1"),
    ] {
        fs::write(sample.join(format!("{name}.py")), body).unwrap();
    }
    git(&["add", "sample"], &repo);
    let text = run(&[]);
    assert_eq!(text.matches("code slop warning: test too deep.").count(), 1, "{text}");
    let path = "4 links: sample/test_t.py → sample/a.py → sample/b.py → sample/c.py → sample/d.py";
    assert!(text.contains(path), "{text}");
    let ids = ["p:sample/test_t.py::test_one", "p:sample/test_t.py::test_two"];
    for id in ids {
        assert!(text.matches(id).count() >= 2, "{text}");
    }
    fs::write(sample.join("d.py"), "number = 2").unwrap();
    for args in [&["--plan", "--json"][..], &["--json"][..]] {
        let report: Value = serde_json::from_str(&run(args)).unwrap();
        assert_eq!(report["inventory"], 3);
        let deep: Vec<_> = report["feedback"].as_array().unwrap().iter().filter(|f| f["kind"] == "deep").collect();
        assert_eq!(deep.len(), 1, "{report}");
        assert_eq!(deep[0]["tests"], json!(ids));
        assert!(deep[0]["nature"].as_str().unwrap().contains(path));
    }
}
