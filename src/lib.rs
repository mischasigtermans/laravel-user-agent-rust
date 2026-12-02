//! Browser, platform, device and robot detection from the user agent, for
//! [Laravel for Rust](https://laravel.com/rust).
//!
//! Take a [`UserAgent`] as a handler argument:
//!
//! ```
//! use laravel_user_agent::UserAgent;
//!
//! async fn home(ua: UserAgent) -> String {
//!     format!("{} on {}", ua.browser().unwrap_or("Unknown"), ua.platform().unwrap_or("Unknown"))
//! }
//! ```
//!
//! Or detect from a user agent string:
//!
//! ```
//! use laravel_user_agent::{UserAgent, DeviceType};
//!
//! let ua = UserAgent::from_user_agent(
//!     "Mozilla/5.0 (iPhone; CPU iPhone OS 17_4 like Mac OS X) AppleWebKit/605.1.15 \
//!      (KHTML, like Gecko) Version/17.4 Mobile/15E148 Safari/604.1",
//! );
//!
//! assert!(ua.is_mobile() && ua.is_phone());
//! assert_eq!(ua.device(), Some("iPhone"));
//! assert_eq!(ua.platform(), Some("iOS"));
//! assert_eq!(ua.version("iOS").as_deref(), Some("17.4"));
//! assert_eq!(ua.device_type(), DeviceType::Phone);
//! ```

mod rules;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

use std::collections::HashMap;
use std::convert::Infallible;
use std::fmt;

use laravel::axum::extract::FromRequestParts;
use laravel::axum::http::HeaderMap;
use laravel::axum::http::request::Parts;
use serde::Serialize;

use pcre2::bytes::Regex;

use crate::rules::devices::Kind;
use crate::rules::{RULES, Rule, headers, matches, mobile};

/// The longest user agent the rules read, in bytes.
const MAX_USER_AGENT: usize = 500;

/// The most kept of any other header, such as `Accept-Language`, in bytes.
const MAX_HEADER: usize = 1_000;

/// What a request's headers say about the browser, platform and device that sent it.
///
/// It keeps only the headers detection reads, never cookies or credentials, and its `Debug`
/// shows what was detected, never the user agent itself or a robot's name.
#[derive(Clone, Default)]
pub struct UserAgent {
    /// The headers detection reads, keyed as `HTTP_USER_AGENT`, the names the rules use, and cut
    /// to what the rules read.
    headers: HashMap<String, Vec<u8>>,
    /// Whether the request had any `CloudFront-` header.
    cloudfront: bool,
    /// The user agent the rules read.
    ua: Option<Vec<u8>>,
}

/// The kind of device, from [`UserAgent::device_type`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DeviceType {
    /// A computer: not a phone, a tablet, a TV or a robot.
    Desktop,
    /// A phone: mobile, but not a tablet.
    Phone,
    /// A tablet.
    Tablet,
    /// A crawler, a spider or another bot.
    Robot,
    /// None of these, such as a TV, or a CloudFront viewer that's none of the others.
    Other,
}

impl DeviceType {
    /// The name in lowercase: `desktop`, `phone`, `tablet`, `robot` or `other`.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Desktop => "desktop",
            Self::Phone => "phone",
            Self::Tablet => "tablet",
            Self::Robot => "robot",
            Self::Other => "other",
        }
    }
}

impl fmt::Display for DeviceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl fmt::Debug for UserAgent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UserAgent")
            .field("browser", &self.browser())
            .field("platform", &self.platform())
            .field("device_type", &self.device_type())
            .field("is_robot", &self.is_robot())
            .finish()
    }
}

impl UserAgent {
    /// Detects from a request's headers: the user agent, and the headers some phones, proxies and
    /// CloudFront add.
    #[must_use]
    pub fn from_headers(headers: &HeaderMap) -> Self {
        let mut server: HashMap<String, Vec<u8>> = HashMap::new();
        let mut cloudfront = false;
        // How much of `Accept-Language` was sent, as one line with its lines joined by `, `. Once
        // it reaches the cap, later lines are ignored, so how the list was split doesn't matter.
        let mut languages_sent = 0;

        for (name, value) in headers {
            // Only `User-Agent` is `HTTP_USER_AGENT`, never a header named `user_agent`.
            if name.as_str().contains('_') {
                continue;
            }
            let key = format!(
                "HTTP_{}",
                name.as_str().to_ascii_uppercase().replace('-', "_")
            );
            cloudfront |= key.starts_with("HTTP_CLOUDFRONT_");
            if !headers::is_read(&key) {
                continue;
            }
            let (value, limit) = if headers::is_user_agent(&key) {
                (trim_start(value.as_bytes()), MAX_USER_AGENT)
            } else {
                (value.as_bytes(), MAX_HEADER)
            };
            let list = key == "HTTP_ACCEPT_LANGUAGE";
            let joined = server.entry(key).or_default();
            if list {
                append_languages(joined, &mut languages_sent, value);
                continue;
            }
            if !joined.is_empty() {
                append_capped(joined, b", ", limit);
            }
            append_capped(joined, value, limit);
        }

        let mut agent = Self {
            headers: server,
            cloudfront,
            ua: None,
        };
        agent.ua = agent.user_agent_from_headers();
        agent
    }

    /// Detects from a user agent string alone.
    #[must_use]
    pub fn from_user_agent(user_agent: &str) -> Self {
        let user_agent = user_agent.as_bytes();

        Self {
            headers: HashMap::new(),
            cloudfront: false,
            ua: (!is_empty(user_agent)).then(|| prepare(user_agent)),
        }
    }

    /// The user agent the detection reads: the `User-Agent` header, plus the extra user agent
    /// headers some phones and proxies send, without leading blanks and cut to 500 bytes.
    #[must_use]
    pub fn user_agent(&self) -> Option<String> {
        self.ua
            .as_deref()
            .map(|ua| String::from_utf8_lossy(ua).into_owned())
    }

    /// Whether the request comes from a phone or a tablet.
    #[must_use]
    pub fn is_mobile(&self) -> bool {
        if self.cloudfront_viewer("HTTP_CLOUDFRONT_IS_MOBILE_VIEWER") == Some(true)
            || self.cloudfront_viewer("HTTP_CLOUDFRONT_IS_TABLET_VIEWER") == Some(true)
        {
            return true;
        }

        if self.is_tv() {
            return false;
        }

        self.mobile_headers()
            || self.matches(&RULES.mobile)
            || self
                .platform()
                .is_some_and(|platform| mobile::PLATFORMS.contains(&platform))
            || self
                .device_rule()
                .is_some_and(|rule| matches!(rule.kind, Some(Kind::Phone | Kind::Tablet)))
            // Every other way `is_tablet` can be true is covered above.
            || self.matches(&RULES.tablet)
    }

    /// Whether the request comes from a tablet.
    #[must_use]
    pub fn is_tablet(&self) -> bool {
        if self.cloudfront_viewer("HTTP_CLOUDFRONT_IS_TABLET_VIEWER") == Some(true) {
            return true;
        }

        if self.is_tv() {
            return false;
        }

        // A browser on an Android phone says `Mobile`, so without it the device is a tablet,
        // unless it's a phone we know. Apps, such as `Dalvik/2.1.0`, say neither.
        match self.device_rule().and_then(|rule| rule.kind) {
            Some(Kind::Tablet) => true,
            Some(Kind::Phone) => false,
            _ => {
                self.matches(&RULES.tablet)
                    || (self.platform() == Some("Android")
                        && self.browser().is_some()
                        && !self.matches(&RULES.mobile))
            }
        }
    }

    /// Whether the request comes from a phone: mobile, but not a tablet.
    #[must_use]
    pub fn is_phone(&self) -> bool {
        self.is_mobile() && !self.is_tablet()
    }

    /// Whether the request comes from a desktop computer: not a phone, a tablet, a TV or a robot.
    #[must_use]
    pub fn is_desktop(&self) -> bool {
        if let Some(desktop) = self.cloudfront_viewer("HTTP_CLOUDFRONT_IS_DESKTOP_VIEWER") {
            return desktop;
        }

        !self.is_mobile() && !self.is_tablet() && !self.is_robot() && !self.is_tv()
    }

    /// Whether the request comes from a crawler, a spider or another bot.
    #[must_use]
    pub fn is_robot(&self) -> bool {
        self.crawler_match().is_some()
    }

    /// The name of the robot, such as `Googlebot`, when the request comes from one.
    #[must_use]
    pub fn robot(&self) -> Option<String> {
        self.crawler_match().map(|name| {
            let mut name = String::from_utf8_lossy(&name).into_owned();

            if let Some(first) = name.get_mut(..1) {
                first.make_ascii_uppercase();
            }

            name
        })
    }

    /// The browser, such as `Chrome`, `Safari` or `Firefox`.
    #[must_use]
    pub fn browser(&self) -> Option<&'static str> {
        self.first_match(&RULES.browsers)
    }

    /// The operating system, such as `Windows`, `macOS`, `iOS` or `Android`.
    #[must_use]
    pub fn platform(&self) -> Option<&'static str> {
        self.first_match(&RULES.platforms)
    }

    /// The device, such as `Macintosh`, `iPhone`, `iPad` or `Samsung`.
    #[must_use]
    pub fn device(&self) -> Option<&'static str> {
        self.device_rule().map(|rule| rule.name)
    }

    /// Whether the request is a robot, a desktop, a phone, a tablet, or none of these. A robot is a
    /// robot whatever device it claims to be.
    #[must_use]
    pub fn device_type(&self) -> DeviceType {
        if self.is_robot() {
            DeviceType::Robot
        } else if self.is_desktop() {
            DeviceType::Desktop
        } else if self.is_phone() {
            DeviceType::Phone
        } else if self.is_tablet() {
            DeviceType::Tablet
        } else {
            DeviceType::Other
        }
    }

    /// Whether the user agent matches a named rule, case-insensitively: a device such as
    /// `iPhone`, an operating system such as `Android`, or a browser such as `Chrome`.
    #[must_use]
    pub fn is(&self, name: &str) -> bool {
        RULES
            .named
            .get(&name.to_ascii_lowercase())
            .is_some_and(|regex| self.matches(regex))
    }

    /// The version of a browser or an operating system, such as `version("Chrome")` or
    /// `version("iOS")`, with dots: iOS's `17_4_1` is `17.4.1`.
    #[must_use]
    pub fn version(&self, name: &str) -> Option<String> {
        let subject = self.ua.as_deref()?;
        let rule = RULES
            .browsers
            .iter()
            .chain(&RULES.platforms)
            .find(|rule| rule.name.eq_ignore_ascii_case(name))?;
        let captures = rule.regex.captures(subject).ok()??;
        let version = (1..captures.len()).find_map(|group| captures.get(group))?;

        Some(String::from_utf8_lossy(version.as_bytes()).replace('_', "."))
    }

    /// The version as a number, with everything after the first separator as decimals: `17_4_1`
    /// is `17.41`. It's for a quick check such as `>= 17.0`, not for ordering: `17.10` and `17.1`
    /// both give `17.1`.
    #[must_use]
    pub fn version_number(&self, name: &str) -> Option<f64> {
        let version = self.version(name)?.replace(['_', ' ', '/'], ".");
        let version = match version.split_once('.') {
            Some((major, rest)) => format!("{major}.{}", rest.replace('.', "")),
            None => version,
        };

        Some(leading_number(&version))
    }

    /// The languages of the `Accept-Language` header, most preferred first, such as
    /// `["nl-nl", "nl", "en"]`. A language sent twice takes its last weight, languages with the
    /// same weight keep the order they were sent in, and one weighted `q=0`, which the browser
    /// refuses, is left out. A member that isn't a language range such as `en-US`, `es-419` or
    /// `*`, with at most a `q` weight from 0 to 1 with up to three decimals, is skipped.
    #[must_use]
    pub fn languages(&self) -> Vec<String> {
        let Some(header) = self
            .headers
            .get("HTTP_ACCEPT_LANGUAGE")
            .filter(|value| !is_empty(value))
        else {
            return Vec::new();
        };

        let mut languages: Vec<(String, f64)> = Vec::new();
        let mut index: HashMap<String, usize> = HashMap::new();

        for member in String::from_utf8_lossy(header).split(',') {
            let Some((language, priority)) = language_member(member) else {
                continue;
            };

            if let Some(&at) = index.get(&language) {
                languages[at].1 = priority;
            } else {
                index.insert(language.clone(), languages.len());
                languages.push((language, priority));
            }
        }

        languages.retain(|&(_, priority)| priority > 0.0);
        languages.sort_by(|(_, a), (_, b)| b.total_cmp(a));
        languages
            .into_iter()
            .map(|(language, _)| language)
            .collect()
    }

    fn matches(&self, regex: &Regex) -> bool {
        self.ua.as_deref().is_some_and(|ua| matches(regex, ua))
    }

    fn first_match(&self, rules: &[Rule]) -> Option<&'static str> {
        self.first_rule(rules).map(|rule| rule.name)
    }

    fn first_rule<'r>(&self, rules: &'r [Rule]) -> Option<&'r Rule> {
        rules.iter().find(|rule| self.matches(&rule.regex))
    }

    /// Whether the user agent says it's a TV or a TV stick.
    fn is_tv(&self) -> bool {
        self.matches(&RULES.tv)
    }

    fn device_rule(&self) -> Option<&'static Rule> {
        self.first_rule(&RULES.devices)
    }

    /// Whether the first mobile header the request sends says it's mobile.
    fn mobile_headers(&self) -> bool {
        for &(header, values) in headers::MOBILE {
            if let Some(sent) = self.headers.get(header) {
                return values.is_empty()
                    || values.iter().any(|value| contains(sent, value.as_bytes()));
            }
        }

        false
    }

    /// What a CloudFront viewer header says, when CloudFront is the only user agent there is.
    fn cloudfront_viewer(&self, header: &str) -> Option<bool> {
        if self.ua.as_deref() != Some(b"Amazon CloudFront") {
            return None;
        }

        self.headers.get(header).map(|value| value == b"true")
    }

    fn user_agent_from_headers(&self) -> Option<Vec<u8>> {
        let mut user_agent = Vec::new();

        for &header in headers::USER_AGENT {
            if let Some(value) = self.headers.get(header).filter(|value| !is_empty(value)) {
                append_joined(&mut user_agent, value);
            }
        }

        if !user_agent.is_empty() {
            return Some(prepare(&user_agent));
        }

        self.cloudfront.then(|| b"Amazon CloudFront".to_vec())
    }

    /// The robot's name: the token holding a robot word, or the first product of a user agent
    /// with a web or email address. Parts that only look like robots are removed first.
    fn crawler_match(&self) -> Option<Vec<u8>> {
        let subject = match self.ua.as_deref().filter(|ua| !is_empty(ua)) {
            Some(ua) => ua.to_vec(),
            None => self.crawler_user_agent(),
        };

        let mut agent = Vec::with_capacity(subject.len());
        let mut last = 0;

        for found in RULES.not_robots.find_iter(&subject) {
            let found = found.ok()?;
            agent.extend_from_slice(&subject[last..found.start()]);
            last = found.end();
        }

        agent.extend_from_slice(&subject[last..]);

        let agent = trim(&agent);

        if agent.is_empty() {
            return None;
        }

        if let Some(found) = RULES.robots.find(agent).ok()? {
            return Some(found.as_bytes().to_vec());
        }

        if !matches(&RULES.contact, agent) {
            return None;
        }

        let captures = RULES.robot_name.captures(agent).ok()??;

        Some(captures.get(1)?.as_bytes().to_vec())
    }

    /// The user agent robots are read from when the request has none: every header bots identify
    /// themselves in, such as `From`.
    fn crawler_user_agent(&self) -> Vec<u8> {
        let mut user_agent = Vec::new();

        for &header in headers::ROBOT {
            if let Some(value) = self.headers.get(header) {
                append_joined(&mut user_agent, value);
            }
        }

        user_agent
    }
}

impl<S: Send + Sync> FromRequestParts<S> for UserAgent {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        Ok(Self::from_headers(&parts.headers))
    }
}

/// Whether a header value says nothing: empty, or `"0"`.
fn is_empty(value: &[u8]) -> bool {
    value.is_empty() || value == b"0"
}

/// Whether a byte is a space, a tab, a line break, NUL or a vertical tab.
fn is_blank(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | b'\r' | b'\0' | b'\x0B')
}

/// Trims blanks from both ends.
fn trim(value: &[u8]) -> &[u8] {
    let value = trim_start(value);
    let end = value
        .iter()
        .rposition(|byte| !is_blank(*byte))
        .map_or(0, |end| end + 1);

    &value[..end]
}

/// Trims blanks from the start.
fn trim_start(value: &[u8]) -> &[u8] {
    let start = value
        .iter()
        .position(|byte| !is_blank(*byte))
        .unwrap_or(value.len());

    &value[start..]
}

/// Appends as much of `value` as fits in `limit` bytes.
fn append_capped(joined: &mut Vec<u8>, value: &[u8], limit: usize) {
    let room = limit.saturating_sub(joined.len());
    joined.extend_from_slice(&value[..value.len().min(room)]);
}

/// Appends one `Accept-Language` line, after `, ` when lines came before it, as far as the first
/// 1,000 bytes of all the lines joined reach. `sent` counts those joined bytes, kept or not. A
/// language the cap cuts off is dropped, not read as the part that fits.
fn append_languages(joined: &mut Vec<u8>, sent: &mut usize, value: &[u8]) {
    if *sent >= MAX_HEADER {
        return;
    }
    let separator: &[u8] = if *sent > 0 { b", " } else { b"" };
    let room = MAX_HEADER - *sent;
    let line = || separator.iter().chain(value);
    let mut field: Vec<u8> = line().take(room).copied().collect();
    *sent += separator.len() + value.len();

    if line().nth(room).is_some_and(|&next| next != b',') {
        let end = field.iter().rposition(|&byte| byte == b',').unwrap_or(0);
        field.truncate(end);
    }
    joined.extend_from_slice(&field);
}

/// Appends a space, when there's something before it, and `value`, never growing past the 500
/// bytes the rules read.
fn append_joined(user_agent: &mut Vec<u8>, value: &[u8]) {
    if !user_agent.is_empty() {
        append_capped(user_agent, b" ", MAX_USER_AGENT);
    }
    append_capped(user_agent, value, MAX_USER_AGENT);
}

/// Trimmed, then cut to 500 bytes.
fn prepare(user_agent: &[u8]) -> Vec<u8> {
    let user_agent = trim(user_agent);

    user_agent[..user_agent.len().min(MAX_USER_AGENT)].to_vec()
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    needle.is_empty()
        || haystack
            .windows(needle.len())
            .any(|window| window == needle)
}

/// An `Accept-Language` member: a basic language range, such as `en-us`, `es-419` or `*`, in
/// lowercase, and its weight, from at most one `q` parameter. Anything else is `None`.
fn language_member(member: &str) -> Option<(String, f64)> {
    let mut parts = member.split(';');
    let language = parts.next()?.trim();
    let priority = match parts.next() {
        None => 1.0,
        Some(parameter) => {
            let (name, value) = parameter.split_once('=')?;
            if !name.trim().eq_ignore_ascii_case("q") {
                return None;
            }
            quality(value.trim())?
        }
    };

    let range = language == "*"
        || language.split('-').enumerate().all(|(at, subtag)| {
            (1..=8).contains(&subtag.len())
                && subtag
                    .bytes()
                    .all(|byte| byte.is_ascii_alphabetic() || (at > 0 && byte.is_ascii_digit()))
        });

    (range && parts.next().is_none()).then(|| (language.to_ascii_lowercase(), priority))
}

/// An `Accept-Language` weight: 0 to 1, with at most three decimals, such as `0.8` or `1.000`.
fn quality(value: &str) -> Option<f64> {
    let (whole, decimals) = value.split_once('.').unwrap_or((value, ""));
    let valid = matches!(whole, "0" | "1")
        && decimals.len() <= 3
        && decimals.bytes().all(|byte| byte.is_ascii_digit())
        && (whole == "0" || decimals.bytes().all(|byte| byte == b'0'));

    valid.then(|| value.parse().ok()).flatten()
}

/// The longest number at the start, after leading whitespace, or 0: `4.0b2` is `4.0`.
fn leading_number(value: &str) -> f64 {
    let value = value.trim_start_matches([' ', '\t', '\n', '\r', '\x0B', '\x0C']);
    let bytes = value.as_bytes();
    let digits = |from: usize| {
        bytes[from..]
            .iter()
            .take_while(|byte| byte.is_ascii_digit())
            .count()
    };

    let mut end = usize::from(matches!(bytes.first(), Some(b'+' | b'-')));
    let integer = digits(end);
    end += integer;

    let mut mantissa = integer;

    if bytes.get(end) == Some(&b'.') {
        let fraction = digits(end + 1);

        if fraction > 0 || integer > 0 {
            end += 1 + fraction;
            mantissa += fraction;
        }
    }

    if mantissa == 0 {
        return 0.0;
    }

    if matches!(bytes.get(end), Some(b'e' | b'E')) {
        let sign = usize::from(matches!(bytes.get(end + 1), Some(b'+' | b'-')));
        let exponent = digits(end + 1 + sign);

        if exponent > 0 {
            end += 1 + sign + exponent;
        }
    }

    value[..end].parse().unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use super::{UserAgent, leading_number};
    use laravel::axum::http::{HeaderMap, HeaderValue};

    #[test]
    fn robot_headers_are_joined_within_500_bytes() {
        let huge = HeaderValue::from_str(&"a".repeat(600)).unwrap();
        let mut map = HeaderMap::new();
        map.insert("from", huge.clone());
        map.insert("sec-ch-ua", huge);

        assert_eq!(
            UserAgent::from_headers(&map).crawler_user_agent().len(),
            500
        );
    }

    #[test]
    fn keeps_only_the_cloudfront_headers_detection_reads() {
        let mut map = HeaderMap::new();
        map.insert(
            "cloudfront-viewer-address",
            HeaderValue::from_static("203.0.113.7:4711"),
        );
        map.insert(
            "cloudfront-is-tablet-viewer",
            HeaderValue::from_static("true"),
        );

        let ua = UserAgent::from_headers(&map);

        assert_eq!(ua.headers.len(), 1);
        assert!(ua.headers.contains_key("HTTP_CLOUDFRONT_IS_TABLET_VIEWER"));
        assert!(ua.is_tablet());
    }

    #[test]
    fn reads_the_leading_number() {
        for (input, expected) in [
            ("17.41", 17.41),
            ("4.0b2", 4.0),
            (" 0.8", 0.8),
            ("abc", 0.0),
            ("1e3x", 1000.0),
            (".5", 0.5),
        ] {
            assert_eq!(leading_number(input), expected, "{input}");
        }
    }
}
