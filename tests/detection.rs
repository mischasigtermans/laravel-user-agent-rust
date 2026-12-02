//! The behaviour a change to the rules is most likely to break: which rule wins when several
//! match, the tablet and robot heuristics, and the headers besides `User-Agent`.

use laravel::axum::http::{HeaderMap, HeaderName, HeaderValue};
use laravel_user_agent::{DeviceType, UserAgent};

fn headers(pairs: &[(&str, &[u8])]) -> UserAgent {
    let mut map = HeaderMap::new();

    for (name, value) in pairs {
        map.append(
            HeaderName::from_bytes(name.as_bytes()).unwrap(),
            HeaderValue::from_bytes(value).unwrap(),
        );
    }

    UserAgent::from_headers(&map)
}

#[test]
fn the_most_specific_browser_wins() {
    for (user_agent, browser, version) in [
        (
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 Edg/131.0.2903.70",
            "Edge",
            "131.0.2903.70",
        ),
        (
            "Mozilla/5.0 (Linux; Android 14; SM-S921B) AppleWebKit/537.36 (KHTML, like Gecko) SamsungBrowser/25.0 Chrome/121.0.0.0 Mobile Safari/537.36",
            "Samsung Internet",
            "25.0",
        ),
        (
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/129.0.0.0 Safari/537.36 OPR/114.0.0.0",
            "Opera",
            "114.0.0.0",
        ),
        (
            "Mozilla/5.0 (iPhone; CPU iPhone OS 17_4 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) CriOS/131.0.6778.73 Mobile/15E148 Safari/604.1",
            "Chrome",
            "131.0.6778.73",
        ),
        (
            "Mozilla/5.0 (iPhone; CPU iPhone OS 17_4 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Mobile/15E148 [FBAN/FBIOS;FBAV/450.0.0.38.108;FBBV/123]",
            "Facebook",
            "450.0.0.38.108",
        ),
        (
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:133.0) Gecko/20100101 Firefox/133.0",
            "Firefox",
            "133.0",
        ),
        (
            "Mozilla/5.0 (Windows NT 6.1; WOW64; Trident/7.0; rv:11.0) like Gecko",
            "Internet Explorer",
            "11.0",
        ),
    ] {
        let ua = UserAgent::from_user_agent(user_agent);

        assert_eq!(ua.browser(), Some(browser), "{user_agent}");
        assert_eq!(
            ua.version(browser).as_deref(),
            Some(version),
            "{user_agent}"
        );
    }
}

#[test]
fn the_most_specific_platform_wins() {
    for (user_agent, platform, version) in [
        (
            "Mozilla/5.0 (Linux; Android 12; HarmonyOS; NOH-AN00) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/99.0.4844.88 Mobile Safari/537.36",
            "HarmonyOS",
            None,
        ),
        (
            "Mozilla/5.0 (X11; CrOS x86_64 14541.0.0) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
            "ChromeOS",
            Some("14541.0.0"),
        ),
        (
            "Mozilla/5.0 (iPad; CPU OS 17_4 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.4 Mobile/15E148 Safari/604.1",
            "iPadOS",
            Some("17.4"),
        ),
        (
            "Mozilla/5.0 (Windows; U; Windows NT 5.1; en-US) AppleWebKit/533.4 (KHTML, like Gecko) Chrome/5.0.375.126 Safari/533.4",
            "Windows",
            Some("5.1"),
        ),
    ] {
        let ua = UserAgent::from_user_agent(user_agent);

        assert_eq!(ua.platform(), Some(platform), "{user_agent}");
        assert_eq!(ua.version(platform).as_deref(), version, "{user_agent}");
    }
}

#[test]
fn model_codes_tell_phones_from_tablets() {
    for (user_agent, device, device_type) in [
        (
            "Mozilla/5.0 (Linux; Android 14; SM-S921B) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Mobile Safari/537.36",
            Some("Samsung"),
            DeviceType::Phone,
        ),
        // A Galaxy Tab that says `Mobile` is still a tablet.
        (
            "Mozilla/5.0 (Linux; Android 14; SM-X710) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Mobile Safari/537.36",
            Some("Samsung"),
            DeviceType::Tablet,
        ),
        // A Xiaomi number code names the maker, and the missing `Mobile` makes it a tablet.
        (
            "Mozilla/5.0 (Linux; Android 11; 21051182G) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/94.0.4606.85 Safari/537.36",
            Some("Xiaomi"),
            DeviceType::Tablet,
        ),
        // A maker the rules don't name: no `Mobile` from a browser makes it a tablet.
        (
            "Mozilla/5.0 (Linux; Android 13; TAB-1234) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
            None,
            DeviceType::Tablet,
        ),
        // An app says neither `Mobile` nor a browser, so it stays a phone.
        (
            "Dalvik/2.1.0 (Linux; U; Android 13; TAB-1234 Build/TP1A)",
            None,
            DeviceType::Phone,
        ),
        // Windows 10 Mobile runs on ARM, like a Surface, but the Lumia is a phone.
        (
            "Mozilla/5.0 (Windows NT 10.0; ARM; Lumia 950) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/52.0.2743.116 Mobile Safari/537.36 Edge/15.15063",
            Some("Nokia"),
            DeviceType::Phone,
        ),
        (
            "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.4 Safari/605.1.15",
            Some("Mac"),
            DeviceType::Desktop,
        ),
    ] {
        let ua = UserAgent::from_user_agent(user_agent);

        assert_eq!(ua.device(), device, "{user_agent}");
        assert_eq!(ua.device_type(), device_type, "{user_agent}");
    }
}

#[test]
fn robots_are_named_by_what_gives_them_away() {
    for (user_agent, robot) in [
        (
            "Mozilla/5.0 AppleWebKit/537.36 (KHTML, like Gecko; compatible; GPTBot/1.2; +https://openai.com/gptbot)",
            Some("GPTBot"),
        ),
        ("python-requests/2.32.3", Some("Python-requests")),
        // No robot word: the web address gives it away, and the first product names it.
        ("Orbiter/1.2 (http://dailyorbit.com/)", Some("Orbiter")),
        (
            "Mozilla/5.0 (compatible; Scrubby/2.2; +http://www.scrubtheweb.com/)",
            Some("Scrubby"),
        ),
        // Phones with `bot` in their model name are not robots.
        (
            "Mozilla/5.0 (Linux; Android 6.0; CUBOT_NOTE_S Build/MRA58K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/52.0.2743.98 Mobile Safari/537.36",
            None,
        ),
        (
            "Mozilla/5.0 (Linux; Android 6.0; IDbot553 Build/MRA58K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/59.0.3071.125 Mobile Safari/537.36",
            None,
        ),
        // An email address in a build ID is not a contact address.
        (
            "Mozilla/5.0 (Linux; U; Android 4.0.4; en-us; MT11i Build/ThilinaC@xda_pureness_14.0) AppleWebKit/534.30 (KHTML, like Gecko) Version/4.0 Mobile Safari/534.30",
            None,
        ),
    ] {
        let ua = UserAgent::from_user_agent(user_agent);

        assert_eq!(ua.robot().as_deref(), robot, "{user_agent}");
        assert_eq!(ua.is_robot(), robot.is_some(), "{user_agent}");
    }
}

#[test]
fn headers_besides_the_user_agent() {
    let desktop = b"Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

    let ua = headers(&[("user-agent", desktop), ("sec-ch-ua-mobile", b"?1")]);
    assert_eq!(ua.device_type(), DeviceType::Phone);

    let ua = headers(&[("user-agent", desktop), ("sec-ch-ua-mobile", b"?0")]);
    assert_eq!(ua.device_type(), DeviceType::Desktop);

    // Opera Mini sends the phone's own user agent in a header of its own.
    let ua = headers(&[
        ("user-agent", b"Opera/9.80 (J2ME/MIDP; Opera Mini/9.80 (S60; SymbOS; Opera Mobi/23.348; U; en) Presto/2.5.25 Version/10.54"),
        ("x-operamini-phone-ua", b"Mozilla/5.0 (Linux; Android 10; SM-A505F) AppleWebKit/537.36"),
    ]);
    assert_eq!(ua.device(), Some("Samsung"));
    assert!(ua.is_mobile());

    // A headless browser that sends no user agent still names itself.
    let ua = headers(&[("sec-ch-ua", b"\"HeadlessChrome\";v=\"131\"")]);
    assert_eq!(ua.robot().as_deref(), Some("HeadlessChrome"));

    // CloudFront decides when it's the only user agent there is.
    let ua = headers(&[("cloudfront-is-tablet-viewer", b"true")]);
    assert_eq!(ua.device_type(), DeviceType::Tablet);
    let ua = headers(&[
        ("cloudfront-is-desktop-viewer", b"false"),
        ("cloudfront-is-mobile-viewer", b"false"),
        ("cloudfront-is-tablet-viewer", b"false"),
    ]);
    assert_eq!(ua.device_type(), DeviceType::Other);
    assert_eq!(
        serde_json::to_string(&DeviceType::Phone).unwrap(),
        r#""phone""#
    );

    // Two user agent headers are read as one, and "0" counts as none.
    let ua = headers(&[("user-agent", b"A"), ("user-agent", b"iPhone")]);
    assert_eq!(ua.user_agent().as_deref(), Some("A, iPhone"));
    assert!(ua.is_phone());
    assert_eq!(headers(&[("user-agent", b"0")]).user_agent(), None);
}

#[test]
fn languages_follow_their_weights() {
    let ua = headers(&[(
        "accept-language",
        b"en;q=0.5, nl-NL, fr;q=0, NL;q=0.9, en;q=0.95",
    )]);

    // A repeated language takes its last weight, and q=0 means not at all.
    assert_eq!(ua.languages(), ["nl-nl", "en", "nl"]);
    assert_eq!(headers(&[]).languages(), Vec::<String>::new());
}

#[test]
fn names_and_versions_read_as_asked() {
    let ua = UserAgent::from_user_agent(
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.6778.73 Safari/537.36",
    );

    assert!(ua.is("chrome") && ua.is("Windows"));
    assert!(!ua.is("Teapot"));
    assert_eq!(ua.version_number("Chrome"), Some(131.067_787_3));
}

#[test]
fn odd_input_is_read_without_panicking() {
    // Bytes that aren't UTF-8.
    let ua = headers(&[(
        "user-agent",
        b"Mozilla/5.0 (iPhone; CPU iPhone OS 17_4 like Mac OS X) \xff\xfe Mobile/15E148",
    )]);
    assert_eq!(ua.device(), Some("iPhone"));

    // Only the first 500 bytes are read.
    let long = format!("{} Googlebot/2.1", "x".repeat(600));
    assert!(!UserAgent::from_user_agent(&long).is_robot());
    assert_eq!(
        UserAgent::from_user_agent(&long)
            .user_agent()
            .unwrap()
            .len(),
        500
    );

    let empty = UserAgent::from_user_agent("");
    assert_eq!(empty.browser(), None);
    assert_eq!(empty.device_type(), DeviceType::Desktop);
}
