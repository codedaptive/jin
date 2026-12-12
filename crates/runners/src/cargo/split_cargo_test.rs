use super::failed_command::LAUNCHERS;
use super::is_flag::is_flag;
use super::reach_words::TARGET_FLAGS;
use super::CargoTestParts;
use crate::run::tool_at;

pub(crate) fn split_cargo_test(run: &[String]) -> Option<CargoTestParts> {
    let cargo = tool_at(run, "cargo", |name| LAUNCHERS.contains(&name))?;
    let (test, command) = run.iter().enumerate().skip(cargo + 1).find(|(_, word)| !word.starts_with('+'))?;
    if command != "test" {
        return None;
    }
    let mut parts = CargoTestParts {
        prefix: run[..=test].to_vec(),
        shared: Vec::new(),
        packages: Vec::new(),
        targets: Vec::new(),
    };
    let mut words = run[test + 1..].iter().take_while(|word| *word != "--");
    while let Some(word) = words.next() {
        match word.as_str() {
            "-p" | "--package" => parts.packages.push(words.next()?.clone()),
            "--bin" | "--test" | "--example" | "--bench" => parts.targets.push(vec![word.clone(), words.next()?.clone()]),
            flag if is_flag(flag, TARGET_FLAGS) => parts.targets.push(vec![word.clone()]),
            _ => match word.strip_prefix("--package=").or_else(|| word.strip_prefix("-p")) {
                Some(name) => parts.packages.push(name.to_owned()),
                None => parts.shared.push(word.clone()),
            },
        }
    }
    Some(parts)
}
