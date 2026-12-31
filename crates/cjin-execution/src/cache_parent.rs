use super::changes::parent;

pub(super) fn cache_parent(name: &str) -> Option<&str> {
    let cache = std::path::Path::new(name).ancestors().find(|p| p.ends_with(cjin_tree::BYTECODE_CACHE))?;
    Some(parent(cache.to_str()?))
}
