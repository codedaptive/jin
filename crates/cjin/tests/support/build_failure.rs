use crate::{scratch_ting::ScratchTing, throwaway_repo::throwaway_repo};
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::{fs, process::Output};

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
        let id = cjin_repo_git::open_repo(repo.path()).unwrap().id;
        let db = cjin_store_db::open_store(state.path(), &id, &id, ccsrv_db::OpenMode::Write).unwrap();
        let earlier = cjin_store::Invocation { caller: "cjin", kind: "show", reason: "", picked: 0, answered: 0, ran: 0, refused: 0, seconds: 0 };
        cjin_store::History::save_invocation(&db, &earlier).unwrap();
        drop(db);
        Self { repo, state, id, ting: ScratchTing::new() }
    }

    pub fn run(&self, damage: bool, args: &[&str]) -> Output {
        let script = self.state.path().join("cargo");
        let store = cjin_store_db::store_path(self.state.path(), &self.id);
        let drop_table = if damage {
            format!("python3 -c 'import sqlite3, sys; con = sqlite3.connect(sys.argv[1]); con.execute(\"DROP TABLE invocations\"); con.commit(); con.close()' '{}' || exit 90\n", store.display())
        } else {
            String::new()
        };
        fs::write(&script, format!("#!/bin/sh\nif [ \"$1\" = build ]; then\n{drop_table}echo 'fixture build failed' >&2\nexit 1\nfi\nexec '{}' \"$@\"\n", env!("CARGO"))).unwrap();
        #[cfg(unix)]
        fs::set_permissions(&script, fs::Permissions::from_mode(0o700)).unwrap();
        self.ting.cjin().current_dir(self.repo.path()).env("CJIN_STATE_DIR", self.state.path())
            .env("CJIN_CCTING", self.state.path().join("not-installed"))
            .env("CARGO", script).args(["prove", "--level", "zut", "--zone", "pkg"]).args(args).output().unwrap()
    }
}
