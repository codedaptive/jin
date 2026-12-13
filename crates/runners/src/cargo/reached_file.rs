use super::module_filter::module_filter;
use super::reached::Reached;

pub(crate) fn reached_file<'a>(file: &'a str, has_main: &dyn Fn(&str) -> bool) -> Option<Reached<'a>> {
    file.strip_suffix(".rs")?;
    let mut tail = file;
    while let Some((part, rest)) = tail.split_once('/') {
        let root = &file[..file.len() - rest.len() - 1];
        match part {
            "src" => {
                let bin = rest == "main.rs" || rest.starts_with("bin/");
                let filter = if bin || rest == "lib.rs" { None } else { module_filter(rest) };
                return Some(Reached::Src { root, filter, bin });
            }
            "tests" => return test_file(file, rest, has_main),
            _ => tail = rest,
        }
    }
    None
}

fn test_file<'a>(file: &'a str, rest: &'a str, has_main: &dyn Fn(&str) -> bool) -> Option<Reached<'a>> {
    let Some((target, path)) = rest.split_once('/') else {
        let target = rest.strip_suffix(".rs")?;
        let root = file.strip_suffix(".rs")?;
        return (!target.is_empty()).then_some(Reached::Test { target, root, filter: None });
    };
    let root = &file[..file.len() - path.len() - 1];
    if target.is_empty() || (path != "main.rs" && !has_main(root)) {
        return None;
    }
    let filter = if path == "main.rs" { None } else { module_filter(path) };
    Some(Reached::Test { target, root, filter })
}
