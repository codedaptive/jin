use super::is_separator;

/// Prefixes well-known keys and tokens are issued with: GitHub, OpenAI-style, Slack, Google and GitLab.
const SECRET_PREFIXES: [&str; 11] =
    ["ghp_", "gho_", "ghs_", "ghu_", "github_pat_", "sk-", "xoxb-", "xoxp-", "xoxa-", "AIza", "glpat-"];

/// How many characters must follow a prefix before the word counts as a token, so a plain word that happens to
/// start with one (`sk-learn`) is kept.
const MIN_AFTER_PREFIX: usize = 8;

/// An AWS access key id: `AKIA` and 16 upper-case letters or digits.
const AWS_KEY_PREFIX: &str = "AKIA";
const AWS_KEY_REST: usize = 16;

/// Where a token starts in `core` (a word's token characters, see `word_core`): 0 when `core` itself has a
/// well-known prefix, is an AWS key id or a JWT (`eyJ` and two dots); else the byte just after the first `=`,
/// lone `:` or `_` that one follows, whatever comes before it (`OPENAI=sk-...`, `case_sk-...`). None when it holds
/// no token.
pub(super) fn secret_token_start(core: &str) -> Option<usize> {
    if is_token(core) {
        return Some(0);
    }
    let bytes = core.as_bytes();
    (0..bytes.len())
        .filter(|&at| bytes[at] == b'_' || is_separator(bytes, at))
        .map(|at| at + 1)
        .find(|&value| is_token(&core[value..]))
}

fn is_token(text: &str) -> bool {
    has_secret_prefix(text) || is_aws_key_id(text) || is_jwt(text)
}

fn has_secret_prefix(text: &str) -> bool {
    SECRET_PREFIXES.iter().any(|prefix| text.strip_prefix(prefix).is_some_and(|rest| rest.len() >= MIN_AFTER_PREFIX))
}

fn is_aws_key_id(text: &str) -> bool {
    text.strip_prefix(AWS_KEY_PREFIX).is_some_and(|rest| {
        rest.len() >= AWS_KEY_REST
            && rest.bytes().take(AWS_KEY_REST).all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit())
    })
}

fn is_jwt(text: &str) -> bool {
    text.starts_with("eyJ") && text.matches('.').count() >= 2
}
