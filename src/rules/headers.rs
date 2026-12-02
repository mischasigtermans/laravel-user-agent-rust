//! The request headers detection reads, named as `HTTP_` plus the header in capitals.

/// Where the user agent is, joined in this order.
pub(crate) const USER_AGENT: &[&str] = &[
    "HTTP_USER_AGENT",
    "HTTP_X_OPERAMINI_PHONE_UA",
    "HTTP_X_DEVICE_USER_AGENT",
    "HTTP_X_ORIGINAL_USER_AGENT",
    "HTTP_DEVICE_STOCK_UA",
];

/// Headers that make a request mobile when sent, or when holding one of the values. The first one
/// sent decides.
pub(crate) const MOBILE: &[(&str, &[&str])] = &[
    ("HTTP_SEC_CH_UA_MOBILE", &["?1"]),
    ("HTTP_X_WAP_PROFILE", &[]),
    ("HTTP_PROFILE", &[]),
    ("HTTP_X_OPERAMINI_PHONE_UA", &[]),
    ("HTTP_ACCEPT", &["application/vnd.wap.xhtml+xml", "text/vnd.wap.wml"]),
];

/// Where a robot without a user agent names itself.
pub(crate) const ROBOT: &[&str] = &[
    "HTTP_FROM",
    "HTTP_SEC_CH_UA",
    "HTTP_X_ORIGINAL_USER_AGENT",
    "HTTP_X_DEVICE_USER_AGENT",
];

/// The CloudFront viewer headers detection reads.
pub(crate) const CLOUDFRONT: &[&str] = &[
    "HTTP_CLOUDFRONT_IS_DESKTOP_VIEWER",
    "HTTP_CLOUDFRONT_IS_MOBILE_VIEWER",
    "HTTP_CLOUDFRONT_IS_TABLET_VIEWER",
];

/// Whether detection reads the header, so it's kept. Nothing else, such as `Cookie`, ever is.
pub(crate) fn is_read(key: &str) -> bool {
    key == "HTTP_ACCEPT_LANGUAGE"
        || CLOUDFRONT.contains(&key)
        || is_user_agent(key)
        || MOBILE.iter().any(|(name, _)| *name == key)
}

/// Whether the header holds a user agent or a robot's name.
pub(crate) fn is_user_agent(key: &str) -> bool {
    USER_AGENT.contains(&key) || ROBOT.contains(&key)
}
