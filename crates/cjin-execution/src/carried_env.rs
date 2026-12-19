pub fn carried_env(names: &[String], pytest: bool) -> impl Iterator<Item = &str> {
    names.iter().map(String::as_str).filter(move |name| !pytest || !cjin_rows::session::lookup(name))
}
