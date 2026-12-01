//! What makes a request mobile, besides a phone or tablet in `devices.rs`.

/// Platforms that only run on phones and tablets.
pub(crate) const PLATFORMS: &[&str] = &["Android", "iOS", "iPadOS", "HarmonyOS", "KaiOS"];

/// Words that only mobile browsers put in their user agent.
pub(crate) const WORDS: &str = r"\bMobile\b|\bMobi\b|\bMobileSafari\b|\bOpera Mini\b|\bWindows Phone\b|\bIEMobile\b|\bBlackBerry\b|\bBB10\b";

/// Words that make a request a tablet. An Android device that doesn't say `Mobile` is one too.
pub(crate) const TABLET_WORDS: &str = r"\bTablet\b(?! PC)";
