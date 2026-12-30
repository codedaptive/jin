use super::{default_levels, read_settings};
use cjin_cases::JinConfig;
use std::path::Path;

pub(crate) fn load_config(top: &Path) -> Result<JinConfig, String> {
    let source = read_settings(top, false)?;
    let mut config = source.config.ok_or_else(|| {
        format!("{}: it is not there. Run cjin init: it writes it with the runners it finds at the top of the repository and drafts \
            the zones. Or write it yourself, starting from:\n{}", source.name.display(), cjin_config::template_for(top))
    })?;
    cjin_runner::set_limits(config.limits.test, config.limits.build);
    default_levels(&mut config, &source.name);
    Ok(config)
}
