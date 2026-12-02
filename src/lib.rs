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
use pcre2::bytes::Regex;
use serde::Serialize;

use crate::rules::devices::Kind;
use crate::rules::{RULES, Rule, headers, matches, mobile};

/// The most of a user agent the rules read, in bytes.
const MAX_USER_AGENT: usize = 500;

/// The most kept of any other header, in bytes.
const MAX_HEADER: usize = 1_000;

/// What a request's headers say about the browser, platform and device that sent it.
///
/// It keeps only the headers detection reads, and its `Debug` shows what was detected, never the
/// user agent itself or a robot's name.
#[derive(Clone, Default)]
pub struct UserAgent {
    /// The headers detection reads, named as `HTTP_USER_AGENT`.
    headers: HashMap<String, Vec<u8>>,
    /// Whether the request had any `CloudFront-` header.
    cloudfront: bool,
    ua: Option<Vec<u8>>,
}

/// The kind of device, from [`UserAgent::device_type`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DeviceType {
    /// A computer.
    Desktop,
    /// A phone.
    Phone,
    /// A tablet.
    Tablet,
    /// A crawler, a spider or another bot.
    Robot,
    /// None of these, such as a TV.
    Other,
}

impl DeviceType {
    /// The name in lowercase, such as `phone`.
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
        let mut kept: HashMap<String, Vec<u8>> = HashMap::new();
        let mut cloudfront = false;

        for (name, value) in headers {
            // Only `User-Agent` is `HTTP_USER_AGENT`, never a header named `user_agent`.
            if name.as_str().contains('_') {
                continue;
            }

            let key = format!("HTTP_{}", name.as_str().to_ascii_uppercase().replace('-', "_"));
            cloudfront |= key.starts_with("HTTP_CLOUDFRONT_");

            if !headers::is_read(&key) {
                continue;
            }

            let (value, limit) = match key.as_str() {
                key if headers::is_user_agent(key) => (trim_start(value.as_bytes()), MAX_USER_AGENT),
                // One byte more, so `languages` can tell whether the cap cut a language off.
                "HTTP_ACCEPT_LANGUAGE" => (value.as_bytes(), MAX_HEADER + 1),
                _ => (value.as_bytes(), MAX_HEADER),
            };

            append(kept.entry(key).or_default(), b", ", value, limit);
        }

        let mut agent = Self {
            headers: kept,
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
            ua: (!is_empty(user_agent)).then(|| prepare(user_agent)),
            ..Self::default()
        }
    }

    /// The user agent the detection reads, trimmed and cut to 500 bytes.
    #[must_use]
    pub fn user_agent(&self) -> Option<String> {
        self.ua.as_deref().map(|ua| String::from_utf8_lossy(ua).into_owned())
    }

    /// Whether the request comes from a phone or a tablet.
    #[must_use]
    pub fn is_mobile(&self) -> bool {
        if self.cloudfront_viewer("HTTP_CLOUDFRONT_IS_MOBILE_VIEWER") == Some(true)
            || self.cloudfront_viewer("HTTP_CLOUDFRONT_IS_TABLET_VIEWER") == Some(true)
        {
            return true;
        }

        if self.matches(&RULES.tv) {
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
            || self.matches(&RULES.tablet)
    }

    /// Whether the request comes from a tablet.
    #[must_use]
    pub fn is_tablet(&self) -> bool {
        if self.cloudfront_viewer("HTTP_CLOUDFRONT_IS_TABLET_VIEWER") == Some(true) {
            return true;
        }

        if self.matches(&RULES.tv) {
            return false;
        }

        // An Android phone's browser says `Mobile`, so without it the device is a tablet. Apps,
        // such as `Dalvik/2.1.0`, say neither.
        match self.device_rule().and_then(|rule| rule.kind) {
            Some(Kind::Tablet) => true,
            Some(Kind::Phone) => false,
            _ => {
                self.matches(&RULES.tablet)
                    || (self.platform() == Some("Android") && self.browser().is_some() && !self.matches(&RULES.mobile))
            }
        }
    }

    /// Whether the request comes from a phone: mobile, but not a tablet.
    #[must_use]
    pub fn is_phone(&self) -> bool {
        self.is_mobile() && !self.is_tablet()
    }

    /// Whether the request comes from a computer: not a phone, a tablet, a TV or a robot.
    #[must_use]
    pub fn is_desktop(&self) -> bool {
        if let Some(desktop) = self.cloudfront_viewer("HTTP_CLOUDFRONT_IS_DESKTOP_VIEWER") {
            return desktop;
        }

        !self.is_mobile() && !self.is_tablet() && !self.is_robot() && !self.matches(&RULES.tv)
    }

    /// Whether the request comes from a crawler, a spider or another bot.
    #[must_use]
    pub fn is_robot(&self) -> bool {
        self.crawler_match().is_some()
    }

    /// The name of the robot, such as `Googlebot`.
    #[must_use]
    pub fn robot(&self) -> Option<String> {
        let mut name = String::from_utf8_lossy(&self.crawler_match()?).into_owned();

        if let Some(first) = name.get_mut(..1) {
            first.make_ascii_uppercase();
        }

        Some(name)
    }

    /// The browser, such as `Chrome`, `Safari` or `Firefox`.
    #[must_use]
    pub fn browser(&self) -> Option<&'static str> {
        self.first_rule(&RULES.browsers).map(|rule| rule.name)
    }

    /// The operating system, such as `Windows`, `macOS`, `iOS` or `Android`.
    #[must_use]
    pub fn platform(&self) -> Option<&'static str> {
        self.first_rule(&RULES.platforms).map(|rule| rule.name)
    }

    /// The device, such as `Mac`, `iPhone`, `iPad` or `Samsung`.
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

    /// Whether the user agent matches a device, platform or browser rule by name, case-insensitively,
    /// such as `iPhone`, `Android` or `Chrome`.
    #[must_use]
    pub fn is(&self, name: &str) -> bool {
        RULES
            .named
            .get(&name.to_ascii_lowercase())
            .is_some_and(|regex| self.matches(regex))
    }

    /// The version of a browser or platform, such as `version("iOS")`, with dots: `17_4_1` is
    /// `17.4.1`.
    #[must_use]
    pub fn version(&self, name: &str) -> Option<String> {
        let rule = RULES
            .browsers
            .iter()
            .chain(&RULES.platforms)
            .find(|rule| rule.name.eq_ignore_ascii_case(name))?;
        let captures = rule.regex.captures(self.ua.as_deref()?).ok()??;

        Some(String::from_utf8_lossy(captures.get(1)?.as_bytes()).replace('_', "."))
    }

    /// The version as a number, with everything after the first dot as decimals: `17.4.1` is
    /// `17.41`. It's for a quick check such as `>= 17.0`, not for ordering: `17.10` and `17.1` are
    /// both `17.1`.
    #[must_use]
    pub fn version_number(&self, name: &str) -> Option<f64> {
        let version = self.version(name)?;

        match version.split_once('.') {
            Some((major, minor)) => format!("{major}.{}", minor.replace('.', "")).parse().ok(),
            None => version.parse().ok(),
        }
    }

    /// The languages of the `Accept-Language` header, most preferred first, such as
    /// `["nl-nl", "nl", "en"]`. Languages weighted `q=0`, and members that aren't a language with an
    /// optional weight, are left out.
    #[must_use]
    pub fn languages(&self) -> Vec<String> {
        let mut header = self.headers.get("HTTP_ACCEPT_LANGUAGE").map_or(&[][..], Vec::as_slice);

        // A language the cap cuts off is dropped, not read as the part that fits.
        if header.len() > MAX_HEADER {
            let end = if header[MAX_HEADER] == b',' {
                MAX_HEADER
            } else {
                header[..MAX_HEADER].iter().rposition(|&byte| byte == b',').unwrap_or(0)
            };
            header = &header[..end];
        }

        let mut languages: Vec<(String, f64)> = Vec::new();

        for (language, priority) in String::from_utf8_lossy(header).split(',').filter_map(language_member) {
            match languages.iter_mut().find(|(sent, _)| *sent == language) {
                Some(sent) => sent.1 = priority,
                None => languages.push((language, priority)),
            }
        }

        languages.retain(|&(_, priority)| priority > 0.0);
        languages.sort_by(|(_, a), (_, b)| b.total_cmp(a));
        languages.into_iter().map(|(language, _)| language).collect()
    }

    fn matches(&self, regex: &Regex) -> bool {
        self.ua.as_deref().is_some_and(|ua| matches(regex, ua))
    }

    fn first_rule<'r>(&self, rules: &'r [Rule]) -> Option<&'r Rule> {
        rules.iter().find(|rule| self.matches(&rule.regex))
    }

    fn device_rule(&self) -> Option<&'static Rule> {
        self.first_rule(&RULES.devices)
    }

    /// Whether the first mobile header the request sends says it's mobile.
    fn mobile_headers(&self) -> bool {
        for &(header, values) in headers::MOBILE {
            if let Some(sent) = self.headers.get(header) {
                return values.is_empty()
                    || values
                        .iter()
                        .any(|value| sent.windows(value.len()).any(|window| window == value.as_bytes()));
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

        for value in headers::USER_AGENT
            .iter()
            .filter_map(|&header| self.headers.get(header))
        {
            if !is_empty(value) {
                append(&mut user_agent, b" ", value, MAX_USER_AGENT);
            }
        }

        if user_agent.is_empty() {
            return self.cloudfront.then(|| b"Amazon CloudFront".to_vec());
        }

        Some(prepare(&user_agent))
    }

    /// The robot's name: the token holding a robot word, or the first product of a user agent
    /// with a web or email address.
    fn crawler_match(&self) -> Option<Vec<u8>> {
        let subject = match self.ua.as_deref().filter(|ua| !is_empty(ua)) {
            Some(ua) => ua.to_vec(),
            None => self.crawler_user_agent(),
        };

        // Parts that only look like robots, such as phone models, go first.
        let mut agent = Vec::with_capacity(subject.len());
        let mut last = 0;

        for found in RULES.not_robots.find_iter(&subject) {
            let found = found.ok()?;
            agent.extend_from_slice(&subject[last..found.start()]);
            last = found.end();
        }

        agent.extend_from_slice(&subject[last..]);
        let agent = trim(&agent);

        if let Some(found) = RULES.robots.find(agent).ok()? {
            return Some(found.as_bytes().to_vec());
        }

        if !matches(&RULES.contact, agent) {
            return None;
        }

        let captures = RULES.robot_name.captures(agent).ok()??;

        Some(captures.get(1)?.as_bytes().to_vec())
    }

    /// Where robots are read from when the request has no user agent, such as `From`.
    fn crawler_user_agent(&self) -> Vec<u8> {
        let mut user_agent = Vec::new();

        for value in headers::ROBOT.iter().filter_map(|&header| self.headers.get(header)) {
            append(&mut user_agent, b" ", value, MAX_USER_AGENT);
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

/// Appends `value`, after `separator` when something came before it, up to `limit` bytes in all.
fn append(joined: &mut Vec<u8>, separator: &[u8], value: &[u8], limit: usize) {
    let separator = if joined.is_empty() { &[][..] } else { separator };
    let room = limit.saturating_sub(joined.len());

    joined.extend(separator.iter().chain(value).take(room));
}

/// Whether a header value says nothing: empty, or `"0"`.
fn is_empty(value: &[u8]) -> bool {
    value.is_empty() || value == b"0"
}

fn is_blank(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | b'\r' | b'\0' | b'\x0B')
}

fn trim(value: &[u8]) -> &[u8] {
    let value = trim_start(value);
    let end = value.iter().rposition(|&byte| !is_blank(byte)).map_or(0, |end| end + 1);

    &value[..end]
}

fn trim_start(value: &[u8]) -> &[u8] {
    let start = value.iter().position(|&byte| !is_blank(byte)).unwrap_or(value.len());

    &value[start..]
}

/// Trimmed, then cut to 500 bytes.
fn prepare(user_agent: &[u8]) -> Vec<u8> {
    let user_agent = trim(user_agent);

    user_agent[..user_agent.len().min(MAX_USER_AGENT)].to_vec()
}

/// An `Accept-Language` member, such as `en-US;q=0.8`: the language range in lowercase, and its
/// weight.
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

/// A weight from 0 to 1, with at most three decimals, such as `0.8` or `1.000`.
fn quality(value: &str) -> Option<f64> {
    let (whole, decimals) = value.split_once('.').unwrap_or((value, ""));
    let valid = matches!(whole, "0" | "1")
        && decimals.len() <= 3
        && decimals.bytes().all(|byte| byte.is_ascii_digit())
        && (whole == "0" || decimals.bytes().all(|byte| byte == b'0'));

    if valid { value.parse().ok() } else { None }
}

#[cfg(test)]
mod tests {
    use super::UserAgent;
    use laravel::axum::http::{HeaderMap, HeaderValue};

    #[test]
    fn robot_headers_are_joined_within_500_bytes() {
        let huge = HeaderValue::from_str(&"a".repeat(600)).unwrap();
        let mut map = HeaderMap::new();
        map.insert("from", huge.clone());
        map.insert("sec-ch-ua", huge);

        assert_eq!(UserAgent::from_headers(&map).crawler_user_agent().len(), 500);
    }

    #[test]
    fn keeps_only_the_cloudfront_headers_detection_reads() {
        let mut map = HeaderMap::new();
        map.insert(
            "cloudfront-viewer-address",
            HeaderValue::from_static("203.0.113.7:4711"),
        );
        map.insert("cloudfront-is-tablet-viewer", HeaderValue::from_static("true"));

        let ua = UserAgent::from_headers(&map);

        assert_eq!(ua.headers.len(), 1);
        assert!(ua.is_tablet());
    }
}
