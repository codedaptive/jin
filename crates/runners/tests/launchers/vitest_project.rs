use super::{expected_version::expected_version, fixture::fixture, run::run, support::TempDir};
use receipts::Verdict;
use runners::TestOutcome;
use std::fs;

pub fn exercise(words: &[&str]) {
    let dir = TempDir::new();
    fs::write(dir.path("package.json"), "{\"private\":true,\"workspaces\":[]}\n").unwrap();
    fs::write(dir.path(".gitignore"), "node_modules/\n").unwrap();
    fs::create_dir_all(dir.path("node_modules/.bin")).unwrap();
    let vitest = procio::which("vitest").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&vitest, dir.path("node_modules/.bin/vitest")).unwrap();
    #[cfg(windows)]
    {
        super::support::script(&dir.path("node_modules/.bin/vitest"), "", &format!("\"{}\" %*\r\n", vitest.display()));
        // yarn 1 registers each node_modules/.bin entry under its file name, so `vitest.cmd` alone is no `vitest`
        // command. npm lays out an extensionless shim beside each .cmd; written here the same way, it names the
        // command, and cmd.exe, given its path with no extension, runs `vitest.cmd` through PATHEXT.
        fs::write(dir.path("node_modules/.bin/vitest"), format!("#!/bin/sh\nexec \"{}\" \"$@\"\n", vitest.display()))
            .unwrap();
    }
    fs::write(dir.path("sample.test.js"), r#"
const fs = require('node:fs');
describe('launcher', () => {
  it('flaky', () => {
    const file = process.env.COUNTER;
    const n = fs.existsSync(file) ? Number(fs.readFileSync(file, 'utf8')) + 1 : 1;
    fs.writeFileSync(file, String(n));
    expect(n).toBeGreaterThan(1);
  });
  it('stable', () => fs.appendFileSync(process.env.STABLE, 'x'));
});
"#).unwrap();
    let check = fixture(&dir, "vitest", words);
    let expected = expected_version(&dir, &check, "vitest");
    let (result, versions) = run(&dir, &check);
    let log = fs::read_to_string(dir.outside("output.log")).unwrap_or_default();
    assert_eq!(result.outcome.verdict, Verdict::Flaky, "{}\n{log}", result.outcome.reason);
    assert_eq!(result.entries.len(), 2, "{log}\n{:?}", result.entries);
    for (name, flaky) in [("sample.test.js > launcher > flaky", true), ("sample.test.js > launcher > stable", false)] {
        let entries: Vec<_> = result.entries.iter().filter(|entry| entry.name == name).collect();
        assert_eq!(entries.len(), 1, "{name}\n{log}\n{:?}", result.entries);
        assert_eq!(entries[0].outcome, TestOutcome::Passed, "{name}\n{log}");
        assert_eq!(entries[0].flaky, flaky, "{name}\n{log}");
    }
    assert_eq!(fs::read_to_string(dir.outside("counter")).unwrap(), "2", "{log}");
    assert_eq!(fs::read_to_string(dir.outside("stable")).unwrap(), "x", "{log}");
    assert_eq!(versions.get("vitest"), Some(&expected), "{versions:?}\n{log}");
}
