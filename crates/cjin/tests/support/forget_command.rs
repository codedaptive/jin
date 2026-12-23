use crate::fixture::Fixture;

pub(super) fn forget_command(fixture: &Fixture, repo: &std::path::Path) -> std::process::Command {
    let mut command = fixture.command();
    command.current_dir(repo).env("CJIN_CONFIG", repo.join("jin.toml")).arg("forget");
    command
}
