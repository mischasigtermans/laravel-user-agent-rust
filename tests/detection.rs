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

#[test]
fn credentials_and_cookies_are_never_kept_or_shown() {
    let mut map = HeaderMap::new();
    map.insert(
        "user-agent",
        HeaderValue::from_static("Mozilla/5.0 (iPhone; CPU iPhone OS 17_4 like Mac OS X)"),
    );
    let mut secret = HeaderValue::from_static("Bearer top-secret-token");
    secret.set_sensitive(true);
    map.insert("authorization", secret);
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

#[test]
fn leading_blanks_dont_use_up_the_user_agent() {
    let user_agent = format!(
        "{}Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/152.0",
        " ".repeat(501)
    );
    let ua = headers(&[("user-agent", user_agent.as_bytes())]);

    assert_eq!(ua.browser(), Some("Chrome"));
    assert_eq!(
        ua.browser(),
        UserAgent::from_user_agent(&user_agent).browser()
    );
}

#[test]
fn huge_headers_are_kept_only_up_to_the_cap() {
    let huge = "a".repeat(1_000_000);
    let ua = headers(&[
        ("user-agent", huge.as_bytes()),
        ("x-device-user-agent", huge.as_bytes()),
    ]);
    assert_eq!(ua.user_agent().unwrap().len(), 500);
}

#[test]
fn phone_models_and_codenames_with_robot_words_are_not_robots() {
    for (user_agent, browser) in [
        // The Billion Capture+ phone.
        (
            "Mozilla/5.0 (Linux; Android 8.1.0; Capture+) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/80.0.3987.87 Mobile Safari/537.36",
            "Chrome",
        ),
        // The Perla phone.
        (
            "Mozilla/5.0 (Linux; Android 8.1.0; Perla) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/83.0.4103.106 Mobile Safari/537.36",
            "Chrome",
        ),
        // Instagram names the HTC Desire 22 Pro's codename, `htc_botdugls`.
        (
            "Mozilla/5.0 (Linux; Android 12; HTC Desire 22 pro Build/SKQ1.220201.001; wv) AppleWebKit/537.36 (KHTML, like Gecko) Version/4.0 Chrome/105.0.5195.136 Mobile Safari/537.36 Instagram 267.0.0.18.93 Android (31/12; 480dpi; 1080x2132; HTC; HTC Desire 22 pro; htc_botdugls; qcom; de_DE; 440638617)",
            "Instagram",
        ),
    ] {
        let ua = UserAgent::from_user_agent(user_agent);

        assert_eq!(ua.robot(), None, "{user_agent}");
        assert_eq!(ua.browser(), Some(browser), "{user_agent}");
        assert_eq!(ua.device_type(), DeviceType::Phone, "{user_agent}");
    }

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
    ] {
        assert_eq!(
            UserAgent::from_user_agent(user_agent).robot().as_deref(),
            Some(robot),
            "{user_agent}"
        );
    }
}

#[test]
fn a_robot_is_a_robot_whatever_device_it_claims() {
    let ua = UserAgent::from_user_agent(
        "Mozilla/5.0 (Linux; Android 6.0.1; Nexus 5X Build/MMB29P) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.6778.204 Mobile Safari/537.36 (compatible; Googlebot/2.1; +http://www.google.com/bot.html)",
    );

    assert_eq!(ua.robot().as_deref(), Some("Googlebot"));
    assert_eq!(ua.device_type(), DeviceType::Robot);
}

#[test]
fn a_cloudfront_tablet_viewer_is_mobile() {
    let ua = headers(&[
        ("cloudfront-is-desktop-viewer", b"false"),
        ("cloudfront-is-mobile-viewer", b"false"),
        ("cloudfront-is-tablet-viewer", b"true"),
    ]);

    assert!(ua.is_tablet() && ua.is_mobile() && !ua.is_phone());
    assert_eq!(ua.device_type(), DeviceType::Tablet);
}

#[test]
fn browsers_that_also_say_safari() {
    for (user_agent, browser, version) in [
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
        assert_eq!(
            ua.version(browser).as_deref(),
            Some(version),
            "{user_agent}"
        );
    }
}

#[test]
fn tvs_are_neither_phones_nor_tablets() {
    for user_agent in [
        "Mozilla/5.0 (Linux; Android 9; KIVI 4K Android TV Build/PTO6.200910.002; wv) AppleWebKit/537.36 (KHTML, like Gecko) Version/4.0 Chrome/94.0.4606.85 Mobile Safari/537.36",
        // Silk on a Fire TV stick.
        "Mozilla/5.0 (Linux; Android 9; AFTEU011) AppleWebKit/537.36 (KHTML, like Gecko) Silk/80.1.145 like Chrome/80.0.3987.119 Safari/537.36",
        "Mozilla/5.0 (Linux; Android 7.1.2; AFTMM Build/NS6265) AppleWebKit/537.36 (KHTML, like Gecko) Silk/91.1.138 like Chrome/91.0.4472.114 Safari/537.36",
        "Mozilla/5.0 (SmartHub; SMART-TV; U; Linux/SmartTV+2013; Maple2012) AppleWebKit/535.20+ (KHTML, like Gecko) SmartTV Safari/535.20+",
    ] {
        let ua = UserAgent::from_user_agent(user_agent);

        assert!(
            !ua.is_mobile() && !ua.is_tablet() && !ua.is_desktop(),
            "{user_agent}"
        );
        assert_eq!(ua.device_type(), DeviceType::Other, "{user_agent}");
    }
}

#[test]
fn oppo_model_codes_are_oppo() {
    for (user_agent, device) in [
        // The OPPO A5 5G.
        (
            "Mozilla/5.0 (Linux; Android 16; CPH2735) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/152.0.0.0 Mobile Safari/537.36",
            "Oppo",
        ),
        // The OnePlus Nord CE 2 Lite.
        (
            "Mozilla/5.0 (Linux; Android 12; CPH2381) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/110.0.0.0 Mobile Safari/537.36",
            "OnePlus",
        ),
    ] {
        assert_eq!(
            UserAgent::from_user_agent(user_agent).device(),
            Some(device),
            "{user_agent}"
        );
    }
}

#[test]
fn languages_read_only_valid_weights() {
    let ua = headers(&[("accept-language", b"en;Q=0.8,fr;q=0.5")]);
    assert_eq!(ua.languages(), ["en", "fr"]);

    // An empty member and a weight that isn't a qvalue are left out.
    let ua = headers(&[("accept-language", b"en,,fr;q=2oops, de;q=1.5, nl;q=0.123")]);
    assert_eq!(ua.languages(), ["en", "nl"]);

    // Equal weights keep the order they were sent in.
    let ua = headers(&[("accept-language", b"de;q=0.5, fr;q=0.5, en;q=1.000")]);
    assert_eq!(ua.languages(), ["en", "de", "fr"]);
}

#[test]
fn versions_are_numbers() {
    let ua = UserAgent::from_user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/...");
    assert_eq!(ua.version("Chrome"), None);

    let ua = UserAgent::from_user_agent(
        "Mozilla/5.0 (iPhone; CPU iPhone OS 17.4.1 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Mobile/15E148",
    );
    assert_eq!(ua.version("iOS").as_deref(), Some("17.4.1"));
}

#[test]
fn debug_shows_what_was_detected_never_the_user_agent() {
    let mut map = HeaderMap::new();
    let mut user_agent = HeaderValue::from_static(
        "Mozilla/5.0 (iPhone; CPU iPhone OS 17_4 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.4 Mobile/15E148 Safari/604.1 secret-session-id",
    );
    user_agent.set_sensitive(true);
    map.insert("user-agent", user_agent);

    let shown = format!("{:?}", UserAgent::from_headers(&map));

    assert_eq!(
        shown,
        r#"UserAgent { browser: Some("Safari"), platform: Some("iOS"), device_type: Phone, is_robot: false }"#
    );
}

#[test]
fn header_names_match_exactly() {
    // `user_agent` isn't `User-Agent`.
    let ua = headers(&[(
        "user_agent",
        b"Mozilla/5.0 (iPhone; CPU iPhone OS 17_4 like Mac OS X)",
    )]);
    assert_eq!(ua.user_agent(), None);
    assert_eq!(ua.device_type(), DeviceType::Desktop);

    // Any `CloudFront-` header says CloudFront sent the request.
    let ua = headers(&[("cloudfront-viewer-country", b"NL")]);
    assert_eq!(ua.user_agent().as_deref(), Some("Amazon CloudFront"));
}

#[test]
fn a_robot_in_the_model_field_or_an_app_package_name() {
    // A product with a version where the model goes is still a robot.
    let ua = UserAgent::from_user_agent(
        "Mozilla/5.0 (Linux; Android 10; ExampleBot/1.0) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Mobile Safari/537.36",
    );
    assert_eq!(ua.robot().as_deref(), Some("ExampleBot"));

    // The Dianping app names its package, `com.dianping.v1`.
    let ua = UserAgent::from_user_agent(
        "Mozilla/5.0 (Linux; Android 4.4.2; GT-I9502 Build/KOT49H) AppleWebKit/537.36 (KHTML, like Gecko) Version/4.0 Chrome/30.0.0.0 Mobile Safari/537.36 MApi 1.0 (com.dianping.v1 7.0.0 om_sd_360sz GT-I9502; Android 4.4.2) MApi 1.0 (com.dianping.v1 7.0.0 om_sd_360sz GT-I9502; Android 4.4.2) efte/1.0 (efte-for-android)",
    );
    assert_eq!(ua.robot(), None);
    assert_eq!(ua.device_type(), DeviceType::Phone);

    // A monitor named for pinging still is one.
    for (user_agent, robot) in [
        ("NodePing", "NodePing"),
        (
            "Mozilla/5.0 (compatible; PingAdmin.Ru/1.2; +http://pingadmin.ru/free_test/)",
            "PingAdmin.Ru",
        ),
    ] {
        assert_eq!(
            UserAgent::from_user_agent(user_agent).robot().as_deref(),
            Some(robot),
            "{user_agent}"
        );
    }
}

#[test]
fn a_tablet_is_mobile() {
    let ua = UserAgent::from_user_agent(
        "Mozilla/5.0 (Linux; U; Sailfish 3.0; Tablet; rv:38.0) Gecko/38.0 Firefox/38.0 SailfishBrowser/1.0",
    );

    assert!(ua.is_tablet() && ua.is_mobile() && !ua.is_phone());
    assert_eq!(ua.device_type(), DeviceType::Tablet);
}

#[test]
fn every_oneplus_and_oppo_cph_code_names_its_maker() {
    for (model, device) in [
        // OnePlus 13s, 15, 15 and Nord 5.
        ("CPH2723", Some("OnePlus")),
        ("CPH2745", Some("OnePlus")),
        ("CPH2749", Some("OnePlus")),
        ("CPH2707", Some("OnePlus")),
        // OnePlus Nord N300 5G, Nord CE 3 5G and Nord N20 SE.
        ("CPH2389", Some("OnePlus")),
        ("CPH2569", Some("OnePlus")),
        ("CPH2469", Some("OnePlus")),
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

        assert_eq!(
            UserAgent::from_user_agent(&user_agent).device(),
            device,
            "{model}"
        );
    }
}

#[test]
fn tvs_in_any_format_but_not_apps_named_after_them() {
    for user_agent in [
        "Mozilla/5.0 (Linux; Android 11; 4K Google TV Stick Build/RTT0.210618.003; wv) AppleWebKit/537.36 (KHTML, like Gecko) Version/4.0 Chrome/101.0.4951.61 Mobile Safari/537.36",
        "Amazon AFTCA002 Kepler/1.1 Hulu/1.43.0 NativeClientPlatform/2025.09.8",
        "Kepler/1.1 (Linux; AFTCL001)",
        "Mozilla/5.0 (AppleTV11,1; CPU OS 11.1 like Mac OS X; en-US)",
    ] {
        assert_eq!(
            UserAgent::from_user_agent(user_agent).device_type(),
            DeviceType::Other,
            "{user_agent}"
        );
    }

    let ua = UserAgent::from_user_agent(
        "AppleTVApp/1.0 (iPhone; CPU iPhone OS 17_4 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Mobile/15E148",
    );
    assert_eq!(ua.device_type(), DeviceType::Phone);
}

#[test]
fn languages_skip_malformed_members() {
    let ua = headers(&[("accept-language", b"fr;q,en;q=0.8")]);
    assert_eq!(ua.languages(), ["en"]);

    let ua = headers(&[(
        "accept-language",
        b"bad tag, nl;q=0.5;q=0.9, de;level=1, toolongsubtag, es-419;q=0.7, *;q=0.1, en-US",
    )]);
    assert_eq!(ua.languages(), ["en-us", "es-419", "*"]);
}

#[test]
fn versions_are_dotted_numbers() {
    let ua = UserAgent::from_user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/1..2.");
    assert_eq!(ua.version("Chrome").as_deref(), Some("1"));

    let ua = UserAgent::from_user_agent(
        "Mozilla/5.0 (iPhone; CPU iPhone OS 17_4__1 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Mobile/15E148",
    );
    assert_eq!(ua.version("iOS").as_deref(), Some("17.4"));
}

#[test]
fn a_language_cut_off_by_the_cap_is_dropped() {
    // `fr;q=0` ends on byte 1,000, the last one kept: French is refused.
    let inside = format!("de,{}fr;q=0,en", " ".repeat(991));
    assert_eq!(
        headers(&[("accept-language", inside.as_bytes())]).languages(),
        ["de"]
    );

    // Four bytes later the cap falls right after `fr`, so the member is dropped, never read as
    // `fr` with the full weight.
    let outside = format!("de,{}fr;q=0,en", " ".repeat(995));
    assert_eq!(
        headers(&[("accept-language", outside.as_bytes())]).languages(),
        ["de"]
    );
}

#[test]
fn debug_never_shows_a_robot_name() {
    for header in ["user-agent", "x-original-user-agent", "from"] {
        let mut map = HeaderMap::new();
        let mut value = HeaderValue::from_static("PrivateBot-ABC/1.0");
        value.set_sensitive(true);
        map.insert(header, value);

        let ua = UserAgent::from_headers(&map);
        let shown = format!("{ua:?}");

        assert!(ua.is_robot(), "{header}");
        assert!(shown.contains("is_robot: true"), "{header}: {shown}");
        assert!(!shown.contains("PrivateBot"), "{header}: {shown}");
    }
}

#[test]
fn ping_is_a_robot_only_as_a_token_of_its_own() {
    let ua = UserAgent::from_user_agent(
        "Shopping/2.0 (iPhone; CPU iPhone OS 17_4 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Mobile/15E148",
    );
    assert_eq!(ua.robot(), None);
    assert_eq!(ua.device_type(), DeviceType::Phone);

    assert_eq!(
        UserAgent::from_user_agent("Ping/1.0").robot().as_deref(),
        Some("Ping")
    );

    // Without `ping`, its email address gives this one away, quoted as it is.
    let ua = UserAgent::from_user_agent("'Cloud mapping experiment. Contact research@pdrlabs.net'");
    assert_eq!(ua.robot().as_deref(), Some("Cloud"));
}

#[test]
fn amazon_tv_models_and_apple_tv_apps() {
    for user_agent in [
        "Amazon;AFTTI43;756a522d9f1648b89e76e80be654456a;;tpapi",
        // The iTunes on an Apple TV.
        "iTunes-AppleTV/4.1",
    ] {
        assert_eq!(
            UserAgent::from_user_agent(user_agent).device_type(),
            DeviceType::Other,
            "{user_agent}"
        );
    }

    // An app named `AppleTV` on an iPhone, with no Apple TV hardware or tvOS.
    let ua = UserAgent::from_user_agent(
        "AppleTV/1.0 (iPhone; CPU iPhone OS 17_4 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Mobile/15E148",
    );
    assert_eq!(ua.device_type(), DeviceType::Phone);
}

#[test]
fn languages_dont_depend_on_how_the_header_is_split() {
    let first = format!("de,{}fr;q=0,en", " ".repeat(995));
    let combined = format!("{first}, nl");

    let one_line = headers(&[("accept-language", combined.as_bytes())]);
    let two_lines = headers(&[
        ("accept-language", first.as_bytes()),
        ("accept-language", b"nl"),
    ]);

    assert_eq!(one_line.languages(), ["de"]);
    assert_eq!(two_lines.languages(), one_line.languages());
}

#[test]
fn robots_found_by_their_address_are_named_after_it() {
    for (user_agent, robot) in [
        (
            "Mozilla/5.0 (compatible; +http://tweetedtimes.com)",
            "Tweetedtimes.com",
        ),
        (
            "Page Modified Pinger (+http://www.pagemodified.com/bots)",
            "Page Modified Pinger",
        ),
        (
            "'Cloud mapping experiment. Contact research@pdrlabs.net'",
            "Cloud",
        ),
        ("Orbiter/1.2 (http://dailyorbit.com/)", "Orbiter"),
    ] {
        assert_eq!(
            UserAgent::from_user_agent(user_agent).robot().as_deref(),
            Some(robot),
            "{user_agent}"
        );
    }
}
