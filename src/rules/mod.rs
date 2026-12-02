//! The detection rules, compiled once, on first use.
//!
//! Every pattern is matched case-insensitively against the user agent's bytes.

mod browsers;
pub(crate) mod devices;
pub(crate) mod headers;
pub(crate) mod mobile;
mod platforms;
pub(crate) mod robots;

use std::collections::HashMap;
use std::sync::LazyLock;

use pcre2::bytes::{Regex, RegexBuilder};

use devices::Kind;

pub(crate) static RULES: LazyLock<Rules> = LazyLock::new(Rules::compile);

/// A rule that names what it matches. Its first group, when it has one, is the version.
pub(crate) struct Rule {
    pub name: &'static str,
    pub kind: Option<Kind>,
    pub regex: Regex,
}

pub(crate) struct Rules {
    pub browsers: Vec<Rule>,
    pub platforms: Vec<Rule>,
    pub devices: Vec<Rule>,
    pub mobile: Regex,
    pub tablet: Regex,
    pub tv: Regex,
    /// Every device, platform and browser rule by lowercase name, for `UserAgent::is`.
    pub named: HashMap<String, Regex>,
    pub robots: Regex,
    pub not_robots: Regex,
    pub contact: Regex,
    pub robot_name: Regex,
}

fn regex(pattern: &str) -> Regex {
    RegexBuilder::new()
        .caseless(true)
        .jit_if_available(true)
        .build(pattern)
        .unwrap_or_else(|error| panic!("the rule {pattern:?} doesn't compile: {error}"))
}

fn rules(list: &[(&'static str, &str)]) -> Vec<Rule> {
    list.iter()
        .map(|&(name, pattern)| Rule {
            name,
            kind: None,
            regex: regex(pattern),
        })
        .collect()
}

impl Rules {
    fn compile() -> Self {
        let mut named: HashMap<String, Vec<&str>> = HashMap::new();
        let all = devices::DEVICES
            .iter()
            .map(|&(name, _, pattern)| (name, pattern))
            .chain(platforms::PLATFORMS.iter().copied())
            .chain(browsers::BROWSERS.iter().copied());

        for (name, pattern) in all {
            named
                .entry(name.to_ascii_lowercase())
                .or_default()
                .push(pattern);
        }

        // A robot is the whole token around one of the words.
        let alternatives = |words: &[&str]| {
            words
                .iter()
                .map(|word| regex_escape(word))
                .collect::<Vec<_>>()
                .join("|")
        };
        let words = alternatives(robots::WORDS);
        let token_words = alternatives(robots::TOKEN_WORDS);

        Self {
            browsers: rules(browsers::BROWSERS),
            platforms: rules(platforms::PLATFORMS),
            devices: devices::DEVICES
                .iter()
                .map(|&(name, kind, pattern)| Rule {
                    name,
                    kind: Some(kind),
                    regex: regex(pattern),
                })
                .collect(),
            mobile: regex(mobile::WORDS),
            tablet: regex(mobile::TABLET_WORDS),
            tv: regex(mobile::TV_WORDS),
            named: named
                .into_iter()
                .map(|(name, patterns)| (name, regex(&patterns.join("|"))))
                .collect(),
            robots: regex(&format!(
                r"[\w.-]*(?:{words})[\w.-]*|(?<![\w.-])[\w-]*(?:{token_words})[\w.-]*"
            )),
            not_robots: regex(robots::NOT_ROBOTS),
            contact: regex(robots::CONTACT),
            robot_name: regex(robots::NAME),
        }
    }
}

fn regex_escape(word: &str) -> String {
    word.chars()
        .flat_map(|c| {
            let escape = c.is_ascii_punctuation() && c != '-' && c != '_';
            escape.then_some('\\').into_iter().chain([c])
        })
        .collect()
}

/// Whether `regex` matches `subject`. A match error, such as a hit backtracking limit, counts as
/// no match.
pub(crate) fn matches(regex: &Regex, subject: &[u8]) -> bool {
    regex.is_match(subject).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::RULES;

    #[test]
    fn every_rule_compiles() {
        assert!(RULES.devices.len() > 30 && RULES.browsers.len() > 15);
    }
}
