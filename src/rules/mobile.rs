//! What makes a request mobile, besides a phone or tablet in `devices.rs`, and what makes it a TV.

/// Platforms that only run on phones and tablets.
pub(crate) const PLATFORMS: &[&str] = &["Android", "iOS", "iPadOS", "HarmonyOS", "KaiOS"];

/// Words that only mobile browsers put in their user agent.
pub(crate) const WORDS: &str =
    r"\bMobile\b|\bMobi\b|\bMobileSafari\b|\bOpera Mini\b|\bWindows Phone\b|\bIEMobile\b|\bBlackBerry\b|\bBB10\b";

/// Words that make a request a tablet. An Android device that doesn't say `Mobile` is one too.
pub(crate) const TABLET_WORDS: &str = r"\bTablet\b(?! PC)";

/// Words only TVs and TV sticks send: Fire TV models start with `AFT`, and Apple TV is its hardware,
/// such as `AppleTV11,1`, not an app named `AppleTV/1.0`. A TV is neither a phone nor a tablet.
pub(crate) const TV_WORDS: &str = r"\bAndroid TV\b|\bGoogle ?TV\b|\bSMART-?TV\b|\bHbbTV/|\bCrKey/|\bRoku/|; AFT[A-Z0-9]{1,10}(?:\)| Build/)|\bAmazon[ ;]AFT[A-Z0-9]{1,10}\b|\bKepler/|\bAppleTV[\d,;]|\biTunes-AppleTV/|\bApple TV(?:;| \d)|\btvOS ?\d";
