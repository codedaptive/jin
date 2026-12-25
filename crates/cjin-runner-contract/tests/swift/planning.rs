// codechi:test zit
use super::*;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn entries(folder: &Path) -> BTreeSet<PathBuf> {
    match fs::read_dir(folder) {
        Ok(entries) => entries.map(|entry| entry.unwrap().path()).collect(),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => BTreeSet::new(),
        Err(error) => panic!("{}: {error}", folder.display()),
    }
}

#[test]
fn planning_list_keeps_stale_folders_and_makes_no_build_entries() {
    let swift = Command::new("swift").arg("--version").output()
        .unwrap_or_else(|error| panic!("real swift is not available: {error}"));
    assert!(swift.status.success(), "real swift is not available: {}", String::from_utf8_lossy(&swift.stderr));
    let tracked: Vec<&str> = FILES.iter().map(|(file, _)| *file).collect();
    fixture("swift", &tracked, |ctx| {
        let top = ctx.evaluator.top();
        for (file, text) in FILES {
            fs::create_dir_all(top.join(file).parent().unwrap()).unwrap();
            fs::write(top.join(file), text).unwrap();
        }
        build_folders::git(top, &["init", "-q"]);
        tracer_fake::settle(top, Some(ctx.state));
        let ting = ting();
        let config = &ctx.config.runners[0];
        let runner = Swift::new(ctx, Some(&ting), 1);
        let found = runner.list(config, "sample").unwrap_or_else(|error| panic!("initial listing: {error:?}"));
        assert!(found.tests.iter().any(|id| id == ID), "{:?}", found.tests);
        assert!(ctx.state.join("swift/described/sample.json").is_file());
        drop(runner);
        let mut child = Command::new(std::env::current_exe().unwrap())
            .arg("--list").stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
        let dead = child.id();
        child.wait().unwrap();
        let ccjin = top.join(".git/ccjin");
        let build = top.join(".build");
        let leftover = ccjin.join(format!(".old-abcd1234-{dead}-1"));
        fs::create_dir_all(&leftover).unwrap();
        let before_ccjin = entries(&ccjin);
        let before_build = entries(&build);
        let runner = Swift::new(ctx, Some(&ting), 1).planning();
        let listing = runner.list(config, "sample");
        assert!(leftover.is_dir(), "planning removed {}", leftover.display());
        assert!(entries(&ccjin).is_subset(&before_ccjin), "planning added an entry under {}", ccjin.display());
        assert!(entries(&build).is_subset(&before_build), "planning added an entry under {}", build.display());
        let lines = cjin_runner::take_removal_lines();
        assert!(!lines.iter().any(|line| line.contains(&leftover.to_string_lossy().to_string())), "{lines:?}");
        let Err(ListingError::Pending { message, .. }) = listing else {
            panic!("expected a pending planning listing");
        };
        assert!(message.contains("sample"), "{message}");
        assert!(message.contains("Next: cjin prove"), "{message}");
    });
}
