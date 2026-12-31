use std::sync::OnceLock;

pub(crate) const UNREAD: &str = "unread";

pub fn jin_build() -> &'static str {
    static BUILD: OnceLock<String> = OnceLock::new();
    BUILD.get_or_init(|| {
        let exe = option_env!("CJIN_BUILD").is_none().then(|| {
            std::env::current_exe().and_then(std::fs::File::open).and_then(crate::exe_digest).ok()
        });
        build_line(env!("CARGO_PKG_VERSION"), option_env!("CJIN_BUILD"), exe.flatten())
    })
}

fn build_line(version: &str, env_build: Option<&str>, exe: Option<String>) -> String {
    let id = env_build.map(str::to_string).or(exe).unwrap_or_else(|| UNREAD.to_string());
    format!("cjin {version} ({id})")
}

#[cfg(test)]
#[path = "jin_build_tests.rs"]
mod tests;
