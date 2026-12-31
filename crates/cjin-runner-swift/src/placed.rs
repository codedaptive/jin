use super::run_folder::RunFolder;

#[derive(Default)]
pub(super) enum Place {
    #[default]
    Undecided,
    Run(RunFolder),
    State,
}
