//! Browsers, by the name `browser()` gives.
//!
//! The first group of a pattern, when it has one, is the version. Browsers built on Chrome also
//! say `Chrome/`, and Chrome also says `Safari/`, so the order matters: in-app and Chromium
//! browsers first, then Chrome, Firefox and Safari.
//!
//! A regex takes the leftmost match, not the first alternative, so a rule whose alternatives go in
//! order of preference writes each as a lookahead from the start: `^(?|(?=.*?A)|(?=.*?B))`.

pub(crate) const BROWSERS: &[(&str, &str)] = &[
    // In-app browsers
    (
        "Facebook",
        r"^(?|(?=.*?\bFBAV/(\d+(?:\.\d+)*))|(?=.*?\bFBAN/)|(?=.*?\bFB_IAB/))",
    ),
    ("Instagram", r"\bInstagram (\d+(?:\.\d+)*)"),
    ("WeChat", r"\bMicroMessenger/(\d+(?:\.\d+)*)"),
    // Built on Chromium, or on their own engine
    ("Edge", r"\bEdg(?:e|A|iOS)?/(\d+(?:\.\d+)*)"),
    ("Opera Mini", r"\b(?:Opera Mini|OPiOS)/(\d+(?:\.\d+)*)"),
    (
        "Opera",
        r"^(?|(?=.*?\bOPR/(\d+(?:\.\d+)*))|(?=.*?\bOPT/(\d+(?:\.\d+)*))|(?=.*?\bOpera\b.*\bVersion/(\d+(?:\.\d+)*))|(?=.*?\bOpera[ /](\d+(?:\.\d+)*))|(?=.*?\bOpera\b))",
    ),
    ("Samsung Internet", r"\bSamsungBrowser/(\d+(?:\.\d+)*)"),
    ("Yandex", r"\bYaBrowser/(\d+(?:\.\d+)*)"),
    ("Vivaldi", r"\bVivaldi/(\d+(?:\.\d+)*)"),
    (
        "DuckDuckGo",
        r"(?|\bDdg/(\d+(?:\.\d+)*)|\bDuckDuckGo/(\d+(?:\.\d+)*))",
    ),
    (
        "UC Browser",
        r"^(?|(?=.*?\bUC ?Browser/(\d+(?:\.\d+)*))|(?=.*?\bUCWEB))",
    ),
    ("Coc Coc", r"\bcoc_coc_browser/(\d+(?:\.\d+)*)"),
    ("Huawei Browser", r"\bHuaweiBrowser/(\d+(?:\.\d+)*)"),
    ("Mi Browser", r"\bMiuiBrowser/(\d+(?:\.\d+)*)"),
    ("Silk", r"\bSilk/(\d+(?:\.\d+)*)"),
    // The big three, and Internet Explorer
    (
        "Chrome",
        r"\b(?:Chrome|HeadlessChrome|CriOS|CrMo)/(\d+(?:\.\d+)*)",
    ),
    ("Firefox", r"\b(?:Firefox|FxiOS)/(\d+(?:\.\d+)*)"),
    (
        "Internet Explorer",
        r"^(?|(?=.*?\bMSIE (\d+(?:\.\d+)*))|(?=.*?\bTrident/.*\brv:(\d+(?:\.\d+)*)))",
    ),
    (
        "Safari",
        r"^(?|(?=.*?\bVersion/(\d+(?:\.\d+)*).*\bSafari/)|(?=.*?\bSafari/)|(?=.*?\bAppleWebKit/.*\bMobile/))",
    ),
];
