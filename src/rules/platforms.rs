//! Operating systems, by the name `platform()` gives.
//!
//! The first group of a pattern, when it has one, is the version; `_` in it reads as `.`. Systems
//! built on another say so too, so the order matters: HarmonyOS before Android, Android and
//! ChromeOS before Linux. Rules with alternatives in order of preference are written as
//! lookaheads, as in `browsers.rs`.

pub(crate) const PLATFORMS: &[(&str, &str)] = &[
    ("HarmonyOS", r"\bHarmonyOS(?:[ /](\d+(?:\.\d+)*))?"),
    ("Android", r"\bAndroid(?:[ /-](\d+(?:\.\d+)*))?"),
    ("KaiOS", r"\bKAIOS(?:/(\d+(?:\.\d+)*))?"),
    ("iPadOS", r"\biPad\b(?:.*\bOS (\d+(?:[._]\d+)*))?"),
    ("iOS", r"\b(?:iPhone|iPod)\b(?:.*\bOS (\d+(?:[._]\d+)*))?"),
    ("ChromeOS", r"\bCrOS \S+ (\d+(?:\.\d+)*)"),
    (
        "Windows",
        r"^(?|(?=.*?\bWindows NT (\d+(?:\.\d+)*))|(?=.*?\bWindows\b))",
    ),
    (
        "macOS",
        r"^(?|(?=.*?\bMac OS X (\d+(?:[._]\d+)*))|(?=.*?\bMacintosh\b))",
    ),
    ("Ubuntu", r"\bUbuntu\b"),
    ("Fedora", r"\bFedora\b"),
    ("FreeBSD", r"\bFreeBSD\b"),
    ("OpenBSD", r"\bOpenBSD\b"),
    ("Linux", r"\bLinux\b|\bX11\b"),
];
