//! The request headers detection reads, named as `HTTP_` plus the header in capitals.

/// Where the user agent is, joined in this order. Opera Mini and some proxies send the phone's own
/// user agent in a header of their own.
pub(crate) const USER_AGENT: &[&str] = &[
    "HTTP_USER_AGENT",
    "HTTP_X_OPERAMINI_PHONE_UA",
    "HTTP_X_DEVICE_USER_AGENT",
    "HTTP_X_ORIGINAL_USER_AGENT",
    "HTTP_DEVICE_STOCK_UA",
];

/// Headers that make a request mobile: sent at all when no values are listed, or holding one of
/// the values. The first one the request sends decides.
pub(crate) const MOBILE: &[(&str, &[&str])] = &[
    ("HTTP_SEC_CH_UA_MOBILE", &["?1"]),
    ("HTTP_X_WAP_PROFILE", &[]),
    ("HTTP_PROFILE", &[]),
    ("HTTP_X_OPERAMINI_PHONE_UA", &[]),
    (
        "HTTP_ACCEPT",
        &["application/vnd.wap.xhtml+xml", "text/vnd.wap.wml"],
    ),
];

/// Where a robot without a user agent names itself, such as `From: googlebot(at)googlebot.com`
/// or `Sec-CH-UA: "HeadlessChrome"`.
pub(crate) const ROBOT: &[&str] = &[
    "HTTP_FROM",
    "HTTP_SEC_CH_UA",
    "HTTP_X_ORIGINAL_USER_AGENT",
    "HTTP_X_DEVICE_USER_AGENT",
];

/// Whether detection reads this header, so [`UserAgent`](crate::UserAgent) keeps it. Everything
/// else, such as `Cookie` and `Authorization`, is never copied.
pub(crate) fn is_read(key: &str) -> bool {
    key == "HTTP_ACCEPT_LANGUAGE"
        || key.starts_with("HTTP_CLOUDFRONT_")
        || USER_AGENT.contains(&key)
        || ROBOT.contains(&key)
        || MOBILE.iter().any(|(name, _)| *name == key)
}
