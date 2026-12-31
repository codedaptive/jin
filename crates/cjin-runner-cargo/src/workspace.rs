pub(super) struct Workspace {
    pub(super) root: String,
    pub(super) packages: Vec<(String, String, Vec<String>)>,
}
