use serde_json::json;

use crate::JinConfig;

pub fn listing_settings(config: &JinConfig) -> String {
    json!([
        ["levels", &config.levels],
        [
            "zones",
            config.zones.iter().map(|zone| json!([&zone.name, &zone.paths])).collect::<Vec<_>>(),
        ],
        [
            "runners",
            config.runners
                .iter()
                .map(|runner| json!([&runner.kind, runner.roots.iter().map(|root| &root.path).collect::<Vec<_>>()]))
                .collect::<Vec<_>>(),
        ],
        ["outside", &config.outside],
        ["caller_env", &config.caller_env],
        ["per_case", &config.feedback.per_case],
    ])
    .to_string()
}
