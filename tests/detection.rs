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

fn sensitive(name: &'static str, value: &'static str) -> HeaderMap {
    let mut value = HeaderValue::from_static(value);
    value.set_sensitive(true);

    HeaderMap::from_iter([(HeaderName::from_static(name), value)])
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
        (
            "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) HeadlessChrome/102.0.5005.182 Safari/537.36",
            "Chrome",
            "102.0.5005.182",
        ),
        (
            "Mozilla/5.0 (iPhone; CPU iPhone OS 7_1_1 like Mac OS X) AppleWebKit/537.51.2 (KHTML, like Gecko) OPiOS/8.0.1.80062 Mobile/11D201 Safari/9537.53",
            "Opera Mini",
            "8.0.1.80062",
        ),
    ] {
        let ua = UserAgent::from_user_agent(user_agent);

        assert_eq!(ua.browser(), Some(browser), "{user_agent}");
        assert_eq!(ua.version(browser).as_deref(), Some(version), "{user_agent}");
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
fn versions_are_dotted_numbers() {
    let ua = UserAgent::from_user_agent(
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.6778.73 Safari/537.36",
    );
    assert!(ua.is("chrome") && ua.is("Windows"));
    assert!(!ua.is("Teapot"));
    assert_eq!(ua.version_number("Chrome"), Some(131.067_787_3));

    for (user_agent, version) in [
        ("Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/...", None),
        ("Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/1..2.", Some("1")),
    ] {
        assert_eq!(
            UserAgent::from_user_agent(user_agent).version("Chrome").as_deref(),
            version,
            "{user_agent}"
        );
    }

    for (os, version) in [("17.4.1", "17.4.1"), ("17_4__1", "17.4")] {
        let ua = UserAgent::from_user_agent(&format!(
            "Mozilla/5.0 (iPhone; CPU iPhone OS {os} like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Mobile/15E148"
        ));
        assert_eq!(ua.version("iOS").as_deref(), Some(version), "{os}");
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
        (
            "Mozilla/5.0 (Linux; U; Sailfish 3.0; Tablet; rv:38.0) Gecko/38.0 Firefox/38.0 SailfishBrowser/1.0",
            None,
            DeviceType::Tablet,
        ),
    ] {
        let ua = UserAgent::from_user_agent(user_agent);

        assert_eq!(ua.device(), device, "{user_agent}");
        assert_eq!(ua.device_type(), device_type, "{user_agent}");
        assert_eq!(ua.is_mobile(), device_type != DeviceType::Desktop, "{user_agent}");
    }
}

#[test]
fn every_oneplus_and_oppo_cph_code_names_its_maker() {
    for (model, device) in [
        // OnePlus 13s, 15, 15 and Nord 5.
        ("CPH2723", Some("OnePlus")),
        ("CPH2745", Some("OnePlus")),
        ("CPH2749", Some("OnePlus")),
        ("CPH2707", Some("OnePlus")),
        // OnePlus Nord N300 5G, Nord CE 3 5G, Nord N20 SE and Nord CE 2 Lite.
        ("CPH2389", Some("OnePlus")),
        ("CPH2569", Some("OnePlus")),
        ("CPH2469", Some("OnePlus")),
        ("CPH2381", Some("OnePlus")),
        // The OPPO A5 5G and Find N2, and a five-digit Oppo code.
        ("CPH2735", Some("Oppo")),
        ("CPH2439", Some("Oppo")),
        ("CPH21859", Some("Oppo")),
        // A code neither maker uses.
        ("CPH2000", None),
    ] {
        let user_agent = format!(
            "Mozilla/5.0 (Linux; Android 15; {model}) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Mobile Safari/537.36"
        );

        assert_eq!(UserAgent::from_user_agent(&user_agent).device(), device, "{model}");
    }
}

#[test]
fn tvs_are_neither_phones_nor_tablets() {
    for user_agent in [
        "Mozilla/5.0 (Linux; Android 9; KIVI 4K Android TV Build/PTO6.200910.002; wv) AppleWebKit/537.36 (KHTML, like Gecko) Version/4.0 Chrome/94.0.4606.85 Mobile Safari/537.36",
        "Mozilla/5.0 (Linux; Android 11; 4K Google TV Stick Build/RTT0.210618.003; wv) AppleWebKit/537.36 (KHTML, like Gecko) Version/4.0 Chrome/101.0.4951.61 Mobile Safari/537.36",
        // Silk on a Fire TV stick.
        "Mozilla/5.0 (Linux; Android 9; AFTEU011) AppleWebKit/537.36 (KHTML, like Gecko) Silk/80.1.145 like Chrome/80.0.3987.119 Safari/537.36",
        "Mozilla/5.0 (Linux; Android 7.1.2; AFTMM Build/NS6265) AppleWebKit/537.36 (KHTML, like Gecko) Silk/91.1.138 like Chrome/91.0.4472.114 Safari/537.36",
        "Mozilla/5.0 (SmartHub; SMART-TV; U; Linux/SmartTV+2013; Maple2012) AppleWebKit/535.20+ (KHTML, like Gecko) SmartTV Safari/535.20+",
        "Amazon AFTCA002 Kepler/1.1 Hulu/1.43.0 NativeClientPlatform/2025.09.8",
        "Kepler/1.1 (Linux; AFTCL001)",
        "Amazon;AFTTI43;756a522d9f1648b89e76e80be654456a;;tpapi",
        "Mozilla/5.0 (AppleTV11,1; CPU OS 11.1 like Mac OS X; en-US)",
        "iTunes-AppleTV/4.1",
    ] {
        let ua = UserAgent::from_user_agent(user_agent);

        assert!(!ua.is_mobile() && !ua.is_tablet() && !ua.is_desktop(), "{user_agent}");
        assert_eq!(ua.device_type(), DeviceType::Other, "{user_agent}");
    }

    // Apps named after Apple TV, on an iPhone.
    for app in ["AppleTVApp/1.0", "AppleTV/1.0"] {
        let ua = UserAgent::from_user_agent(&format!(
            "{app} (iPhone; CPU iPhone OS 17_4 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Mobile/15E148"
        ));
        assert_eq!(ua.device_type(), DeviceType::Phone, "{app}");
    }
}

#[test]
fn robots_are_named_by_what_gives_them_away() {
    for (user_agent, robot) in [
        (
            "Mozilla/5.0 (compatible; Googlebot/2.1; +http://www.google.com/bot.html)",
            "Googlebot",
        ),
        (
            "Mozilla/5.0 AppleWebKit/537.36 (KHTML, like Gecko; compatible; GPTBot/1.2; +https://openai.com/gptbot)",
            "GPTBot",
        ),
        (
            "Mozilla/5.0 AppleWebKit/537.36 (KHTML, like Gecko; compatible; ClaudeBot/1.0; +claudebot@anthropic.com)",
            "ClaudeBot",
        ),
        (
            "Mozilla/5.0 AppleWebKit/537.36 (KHTML, like Gecko; compatible; PerplexityBot/1.0; +https://perplexity.ai/perplexitybot)",
            "PerplexityBot",
        ),
        (
            "Mozilla/5.0 (compatible; bingbot/2.0; +http://www.bing.com/bingbot.htm)",
            "Bingbot",
        ),
        ("python-requests/2.32.3", "Python-requests"),
        ("Ping/1.0", "Ping"),
        ("NodePing", "NodePing"),
        (
            "Mozilla/5.0 (compatible; PingAdmin.Ru/1.2; +http://pingadmin.ru/free_test/)",
            "PingAdmin.Ru",
        ),
        // No robot word: the address gives it away, and the first product or the address names it.
        ("Orbiter/1.2 (http://dailyorbit.com/)", "Orbiter"),
        (
            "Mozilla/5.0 (compatible; Scrubby/2.2; +http://www.scrubtheweb.com/)",
            "Scrubby",
        ),
        ("Mozilla/5.0 (compatible; +http://tweetedtimes.com)", "Tweetedtimes.com"),
        (
            "Page Modified Pinger (+http://www.pagemodified.com/bots)",
            "Page Modified Pinger",
        ),
        ("'Cloud mapping experiment. Contact research@pdrlabs.net'", "Cloud"),
        // A product with a version where the model goes.
        (
            "Mozilla/5.0 (Linux; Android 10; ExampleBot/1.0) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Mobile Safari/537.36",
            "ExampleBot",
        ),
    ] {
        let ua = UserAgent::from_user_agent(user_agent);

        assert_eq!(ua.robot().as_deref(), Some(robot), "{user_agent}");
        assert_eq!(ua.device_type(), DeviceType::Robot, "{user_agent}");
    }

    // A robot is a robot whatever device it claims.
    let ua = UserAgent::from_user_agent(
        "Mozilla/5.0 (Linux; Android 6.0.1; Nexus 5X Build/MMB29P) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.6778.204 Mobile Safari/537.36 (compatible; Googlebot/2.1; +http://www.google.com/bot.html)",
    );
    assert_eq!(ua.device_type(), DeviceType::Robot);
}

#[test]
fn words_that_only_look_like_robots() {
    for user_agent in [
        "Mozilla/5.0 (Linux; Android 6.0; CUBOT_NOTE_S Build/MRA58K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/52.0.2743.98 Mobile Safari/537.36",
        "Mozilla/5.0 (Linux; Android 6.0; IDbot553 Build/MRA58K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/59.0.3071.125 Mobile Safari/537.36",
        // An email address in a build ID.
        "Mozilla/5.0 (Linux; U; Android 4.0.4; en-us; MT11i Build/ThilinaC@xda_pureness_14.0) AppleWebKit/534.30 (KHTML, like Gecko) Version/4.0 Mobile Safari/534.30",
        // The Billion Capture+ and the Perla.
        "Mozilla/5.0 (Linux; Android 8.1.0; Capture+) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/80.0.3987.87 Mobile Safari/537.36",
        "Mozilla/5.0 (Linux; Android 8.1.0; Perla) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/83.0.4103.106 Mobile Safari/537.36",
        // Instagram names the HTC Desire 22 Pro's codename, `htc_botdugls`.
        "Mozilla/5.0 (Linux; Android 12; HTC Desire 22 pro Build/SKQ1.220201.001; wv) AppleWebKit/537.36 (KHTML, like Gecko) Version/4.0 Chrome/105.0.5195.136 Mobile Safari/537.36 Instagram 267.0.0.18.93 Android (31/12; 480dpi; 1080x2132; HTC; HTC Desire 22 pro; htc_botdugls; qcom; de_DE; 440638617)",
        // The Dianping app names its package, `com.dianping.v1`.
        "Mozilla/5.0 (Linux; Android 4.4.2; GT-I9502 Build/KOT49H) AppleWebKit/537.36 (KHTML, like Gecko) Version/4.0 Chrome/30.0.0.0 Mobile Safari/537.36 MApi 1.0 (com.dianping.v1 7.0.0 om_sd_360sz GT-I9502; Android 4.4.2) MApi 1.0 (com.dianping.v1 7.0.0 om_sd_360sz GT-I9502; Android 4.4.2) efte/1.0 (efte-for-android)",
        "Shopping/2.0 (iPhone; CPU iPhone OS 17_4 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Mobile/15E148",
    ] {
        let ua = UserAgent::from_user_agent(user_agent);

        assert_eq!(ua.robot(), None, "{user_agent}");
        assert_eq!(ua.device_type(), DeviceType::Phone, "{user_agent}");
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

    // Two user agent headers are read as one, and "0" counts as none.
    let ua = headers(&[("user-agent", b"A"), ("user-agent", b"iPhone")]);
    assert_eq!(ua.user_agent().as_deref(), Some("A, iPhone"));
    assert!(ua.is_phone());
    assert_eq!(headers(&[("user-agent", b"0")]).user_agent(), None);

    // `user_agent` isn't `User-Agent`.
    let ua = headers(&[("user_agent", b"Mozilla/5.0 (iPhone; CPU iPhone OS 17_4 like Mac OS X)")]);
    assert_eq!(ua.user_agent(), None);
    assert_eq!(ua.device_type(), DeviceType::Desktop);
}

#[test]
fn cloudfront_decides_when_its_the_only_user_agent() {
    let ua = headers(&[("cloudfront-is-tablet-viewer", b"true")]);
    assert_eq!(ua.device_type(), DeviceType::Tablet);

    let ua = headers(&[
        ("cloudfront-is-desktop-viewer", b"false"),
        ("cloudfront-is-mobile-viewer", b"false"),
        ("cloudfront-is-tablet-viewer", b"true"),
    ]);
    assert!(ua.is_tablet() && ua.is_mobile() && !ua.is_phone());

    let ua = headers(&[
        ("cloudfront-is-desktop-viewer", b"false"),
        ("cloudfront-is-mobile-viewer", b"false"),
        ("cloudfront-is-tablet-viewer", b"false"),
    ]);
    assert_eq!(ua.device_type(), DeviceType::Other);
    assert_eq!(serde_json::to_string(&DeviceType::Phone).unwrap(), r#""phone""#);

    // Any `CloudFront-` header says CloudFront sent the request.
    let ua = headers(&[("cloudfront-viewer-country", b"NL")]);
    assert_eq!(ua.user_agent().as_deref(), Some("Amazon CloudFront"));
}

#[test]
fn languages_follow_their_weights() {
    for (header, languages) in [
        // A repeated language takes its last weight, and q=0 means not at all.
        (
            &b"en;q=0.5, nl-NL, fr;q=0, NL;q=0.9, en;q=0.95"[..],
            &["nl-nl", "en", "nl"][..],
        ),
        (b"en;Q=0.8,fr;q=0.5", &["en", "fr"]),
        // Equal weights keep the order they were sent in.
        (b"de;q=0.5, fr;q=0.5, en;q=1.000", &["en", "de", "fr"]),
        // Members that aren't a language with a valid weight are left out.
        (b"en,,fr;q=2oops, de;q=1.5, nl;q=0.123", &["en", "nl"]),
        (b"fr;q,en;q=0.8", &["en"]),
        (
            b"bad tag, nl;q=0.5;q=0.9, de;level=1, toolongsubtag, es-419;q=0.7, *;q=0.1, en-US",
            &["en-us", "es-419", "*"],
        ),
    ] {
        assert_eq!(headers(&[("accept-language", header)]).languages(), languages);
    }

    assert_eq!(headers(&[]).languages(), Vec::<String>::new());
}

#[test]
fn a_language_cut_off_by_the_cap_is_dropped() {
    // `fr;q=0` ends on byte 1,000, the last one kept: French is refused.
    let inside = format!("de,{}fr;q=0,en", " ".repeat(991));
    assert_eq!(headers(&[("accept-language", inside.as_bytes())]).languages(), ["de"]);

    // Four bytes later the cap falls right after `fr`, so it's dropped, not read with the full weight.
    let outside = format!("de,{}fr;q=0,en", " ".repeat(995));
    assert_eq!(headers(&[("accept-language", outside.as_bytes())]).languages(), ["de"]);

    // The same, however the header is split.
    let one_line = format!("{outside}, nl");
    assert_eq!(headers(&[("accept-language", one_line.as_bytes())]).languages(), ["de"]);
    let split = headers(&[("accept-language", outside.as_bytes()), ("accept-language", b"nl")]);
    assert_eq!(split.languages(), ["de"]);
}

#[test]
fn odd_and_huge_input_is_read_without_panicking() {
    // Bytes that aren't UTF-8.
    let ua = headers(&[(
        "user-agent",
        b"Mozilla/5.0 (iPhone; CPU iPhone OS 17_4 like Mac OS X) \xff\xfe Mobile/15E148",
    )]);
    assert_eq!(ua.device(), Some("iPhone"));

    // Only the first 500 bytes are read.
    let long = UserAgent::from_user_agent(&format!("{} Googlebot/2.1", "x".repeat(600)));
    assert!(!long.is_robot());
    assert_eq!(long.user_agent().unwrap().len(), 500);

    let huge = "a".repeat(1_000_000);
    let ua = headers(&[
        ("user-agent", huge.as_bytes()),
        ("x-device-user-agent", huge.as_bytes()),
    ]);
    assert_eq!(ua.user_agent().unwrap().len(), 500);

    // Leading blanks don't use them up.
    let padded = format!(
        "{}Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/152.0",
        " ".repeat(501)
    );
    assert_eq!(headers(&[("user-agent", padded.as_bytes())]).browser(), Some("Chrome"));
    assert_eq!(UserAgent::from_user_agent(&padded).browser(), Some("Chrome"));

    let empty = UserAgent::from_user_agent("");
    assert_eq!(empty.browser(), None);
    assert_eq!(empty.device_type(), DeviceType::Desktop);
}

#[test]
fn debug_shows_what_was_detected_never_the_user_agent() {
    let ua = UserAgent::from_headers(&sensitive(
        "user-agent",
        "Mozilla/5.0 (iPhone; CPU iPhone OS 17_4 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.4 Mobile/15E148 Safari/604.1 secret-session-id",
    ));
    assert_eq!(
        format!("{ua:?}"),
        r#"UserAgent { browser: Some("Safari"), platform: Some("iOS"), device_type: Phone, is_robot: false }"#
    );

    for header in ["user-agent", "x-original-user-agent", "from"] {
        let ua = UserAgent::from_headers(&sensitive(header, "PrivateBot-ABC/1.0"));
        let shown = format!("{ua:?}");

        assert!(shown.contains("is_robot: true"), "{header}: {shown}");
        assert!(!shown.contains("PrivateBot"), "{header}: {shown}");
    }
}

#[test]
fn credentials_and_cookies_are_never_kept_or_shown() {
    let mut map = sensitive("authorization", "Bearer top-secret-token");
    map.insert(
        "user-agent",
        HeaderValue::from_static("Mozilla/5.0 (iPhone; CPU iPhone OS 17_4 like Mac OS X)"),
    );
    map.insert(
        "cookie",
        HeaderValue::from_static("laravel_session=session-cookie-value"),
    );
    map.insert("x-api-key", HeaderValue::from_static("api-key-value"));

    let shown = format!("{:?}", UserAgent::from_headers(&map));

    assert!(shown.contains("iOS") && shown.contains("Phone"), "{shown}");
    for leaked in ["top-secret", "session-cookie", "api-key", "84, 111"] {
        assert!(!shown.contains(leaked), "{leaked} in {shown}");
    }
}
