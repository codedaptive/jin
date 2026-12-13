pub(crate) struct ReachPackage<'a> {
    pub(crate) own_package: Option<&'a str>,
    pub(crate) own_manifest: &'a dyn Fn(&str) -> bool,
    pub(crate) lib: bool,
    pub(crate) has_main: &'a dyn Fn(&str) -> bool,
    pub(crate) moved: &'a dyn Fn(&str) -> bool,
}
