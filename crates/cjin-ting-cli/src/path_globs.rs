const GLOB_BYTES: usize = 64 * 1024;

pub fn path_globs(among: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut parts: Vec<String> = Vec::new();
    let mut size = 0;
    for path in among {
        let part = format!("{path},{path}/**");
        if !parts.is_empty() && size + part.len() + 1 > GLOB_BYTES {
            out.push(format!("/{{{}}}", parts.join(",")));
            parts.clear();
            size = 0;
        }
        size += part.len() + 1;
        parts.push(part);
    }
    if !parts.is_empty() {
        out.push(format!("/{{{}}}", parts.join(",")));
    }
    out
}
