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
        r"^(?|(?=.*?\bFBAV/([\d.]+))|(?=.*?\bFBAN/)|(?=.*?\bFB_IAB/))",
    ),
    ("Instagram", r"\bInstagram ([\d.]+)"),
    ("WeChat", r"\bMicroMessenger/([\d.]+)"),
    // Built on Chromium, or on their own engine
    ("Edge", r"\bEdg(?:e|A|iOS)?/([\d.]+)"),
    ("Opera Mini", r"\bOpera Mini/([\d.]+)"),
    (
        "Opera",
        r"^(?|(?=.*?\bOPR/([\d.]+))|(?=.*?\bOPT/([\d.]+))|(?=.*?\bOpera\b.*\bVersion/([\d.]+))|(?=.*?\bOpera[ /]([\d.]+))|(?=.*?\bOpera\b))",
    ),
    ("Samsung Internet", r"\bSamsungBrowser/([\d.]+)"),
    ("Yandex", r"\bYaBrowser/([\d.]+)"),
    ("Vivaldi", r"\bVivaldi/([\d.]+)"),
    ("DuckDuckGo", r"(?|\bDdg/([\d.]+)|\bDuckDuckGo/([\d.]+))"),
    (
        "UC Browser",
        r"^(?|(?=.*?\bUC ?Browser/([\d.]+))|(?=.*?\bUCWEB))",
    ),
    ("Coc Coc", r"\bcoc_coc_browser/([\d.]+)"),
    ("Huawei Browser", r"\bHuaweiBrowser/([\d.]+)"),
    ("Mi Browser", r"\bMiuiBrowser/([\d.]+)"),
    ("Silk", r"\bSilk/([\d.]+)"),
    // The big three, and Internet Explorer
    ("Chrome", r"\b(?:Chrome|CriOS|CrMo)/([\d.]+)"),
    ("Firefox", r"\b(?:Firefox|FxiOS)/([\d.]+)"),
    (
        "Internet Explorer",
        r"^(?|(?=.*?\bMSIE ([\d.]+))|(?=.*?\bTrident/.*\brv:([\d.]+)))",
    ),
    (
        "Safari",
        r"^(?|(?=.*?\bVersion/([\d.]+).*\bSafari/)|(?=.*?\bSafari/)|(?=.*?\bAppleWebKit/.*\bMobile/))",
    ),
];
