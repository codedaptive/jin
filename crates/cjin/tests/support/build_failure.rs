use crate::{
    interpreter::interpreter,
    scratch_ting::{batch_safe, write_program, ScratchTing},
    throwaway_repo::throwaway_repo,
};
use std::{fs, process::Output};

const DROP_INVOCATIONS: &str = "import sqlite3, sys
con = sqlite3.connect(sys.argv[1])
con.execute('DROP TABLE invocations')
con.commit()
con.close()
";

pub struct BuildFailure {
    pub repo: tempfile::TempDir,
    pub state: tempfile::TempDir,
    pub id: String,
    ting: ScratchTing,
}

impl BuildFailure {
    pub fn new() -> Self {
        let repo = throwaway_repo(&[
            ("jin.toml", "levels=['zut','zit']\n[[runner]]\nname='rust'\nkind='cargo'\nroots=['pkg']\n[[zone]]\nname='pkg'\npaths=['pkg']\n"),
            ("pkg/Cargo.toml", "[package]\nname='sample'\nversion='0.1.0'\nedition='2021'\n"),
            ("pkg/Cargo.lock", "version = 3\n\n[[package]]\nname = 'sample'\nversion = '0.1.0'\n"),
            ("pkg/src/lib.rs", "// codechi:test zut\n#[test] fn sample() {}\n"),
            (".gitignore", "target/\n"),
        ]);
        let state = tempfile::tempdir().unwrap();
        let id = cjin_repo_git::open_repo(repo.path()).unwrap().id.expect("fixture repository has a commit");
        let db = cjin_store_db::open_store(state.path(), cjin_store_db::repo_folder_name(&id, cfg!(windows)), &id, ccsrv_db::OpenMode::Write).unwrap();
        let earlier = cjin_store::Invocation { caller: "cjin", kind: "show", reason: "", picked: 0, answered: 0, ran: 0, refused: 0, seconds: 0 };
        cjin_store::History::save_invocation(&db, &earlier).unwrap();
        drop(db);
        Self { repo, state, id, ting: ScratchTing::stand_in() }
    }

    pub fn run(&self, damage: bool, args: &[&str]) -> Output {
        let store = cjin_store_db::store_path(self.state.path(), cjin_store_db::repo_folder_name(&self.id, cfg!(windows)));
        let drop_table = self.state.path().join("drop_invocations.py");
        fs::write(&drop_table, DROP_INVOCATIONS).unwrap();
        let step = [interpreter(), drop_table.to_str().unwrap().into(), store.to_str().unwrap().into()];
        let (unix_step, windows_step) = if damage {
            (
                format!("{} || exit 90\n", step.each_ref().map(|part| sh_quoted(part)).join(" ")),
                format!("{} || exit /b 90\r\n", step.each_ref().map(|part| format!("\"{}\"", batch_safe(part))).join(" ")),
            )
        } else {
            Default::default()
        };
        let script = write_program(
            &self.state.path().join("cargo"),
            &format!("#!/bin/sh\nif [ \"$1\" = build ]; then\n{unix_step}echo 'fixture build failed' >&2\nexit 1\nfi\nexec {} \"$@\"\n", sh_quoted(env!("CARGO"))),
            &format!("@echo off\r\nif \"%~1\"==\"build\" goto build\r\n\"{}\" %*\r\nexit /b %ERRORLEVEL%\r\n:build\r\n{windows_step}echo fixture build failed 1>&2\r\nexit /b 1\r\n", batch_safe(env!("CARGO"))),
        );
        self.ting.cjin().current_dir(self.repo.path()).env("CJIN_STATE_DIR", self.state.path())
            .env("CJIN_CCTING", self.state.path().join("not-installed"))
            .env("CARGO", script).args(["prove", "--level", "zut", "--zone", "pkg"]).args(args).output().unwrap()
    }

    #[allow(dead_code)]
    pub fn diagnosis(&self, output: &Output) -> String {
        format!(
            "stderr: {}\ntool faults: {}\ninvocations: {}",
            String::from_utf8_lossy(&output.stderr),
            self.ting.tool_faults(),
            self.invocations().unwrap_or_else(|e| e.to_string())
        )
    }

    #[allow(dead_code)]
    fn invocations(&self) -> rusqlite::Result<String> {
        let conn = rusqlite::Connection::open(cjin_store_db::store_path(self.state.path(), cjin_store_db::repo_folder_name(&self.id, cfg!(windows))))?;
        let mut query = conn.prepare("SELECT kind, reason, caller FROM invocations ORDER BY id")?;
        let rows = query.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
            .collect::<rusqlite::Result<Vec<(String, String, String)>>>()?;
        Ok(format!("{rows:?}"))
    }
}

fn sh_quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}
