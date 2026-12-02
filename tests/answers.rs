//! The expected answers for 492 requests: phones, tablets, desktops and 149 robots across most of
//! the browsers, platforms and makers the rules know, CloudFront and WAP headers, and
//! `Accept-Language`.

use laravel::axum::http::{HeaderMap, HeaderName, HeaderValue};
use laravel_user_agent::UserAgent;
use serde_json::{Value, json};

fn ua(headers: &Value) -> UserAgent {
    let mut map = HeaderMap::new();

    for (key, value) in headers.as_object().unwrap() {
        let name = key
            .trim_start_matches("HTTP_")
            .replace('_', "-")
            .to_ascii_lowercase();
        map.insert(
            HeaderName::from_bytes(name.as_bytes()).unwrap(),
            HeaderValue::from_bytes(value.as_str().unwrap().as_bytes()).unwrap(),
        );
    }

    UserAgent::from_headers(&map)
}

fn answers(ua: &UserAgent) -> Value {
    let browser = ua.browser();
    let platform = ua.platform();
    let is = [
        "Chrome", "iphone", "Android", "Windows", "Samsung", "iPad", "Safari", "macOS",
    ]
    .map(|name| ua.is(name));

    json!({
        "mobile": ua.is_mobile(),
        "tablet": ua.is_tablet(),
        "phone": ua.is_phone(),
        "desktop": ua.is_desktop(),
        "robot": ua.is_robot(),
        "robot_name": ua.robot(),
        "browser": browser,
        "platform": platform,
        "device": ua.device(),
        "type": ua.device_type().as_str(),
        "browser_version": browser.and_then(|browser| ua.version(browser)),
        "platform_version": platform.and_then(|platform| ua.version(platform)),
        "platform_number": platform.and_then(|platform| ua.version_number(platform)),
        "is": is,
        "languages": ua.languages(),
    })
}

#[test]
fn gives_the_expected_answers() {
    let cases: Vec<Value> = serde_json::from_str(include_str!("answers.json")).unwrap();
    let bless = std::env::var_os("BLESS").is_some();
    let mut blessed = Vec::new();
    let mut failures = Vec::new();

    for case in &cases {
        let actual = answers(&ua(&case["headers"]));

        if bless {
            blessed.push(json!({ "headers": case["headers"], "expected": actual }));
        } else if actual != case["expected"] {
            failures.push(format!(
                "{}\n  expected {}\n  actual   {actual}",
                case["headers"], case["expected"]
            ));
        }
    }

    if bless {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/answers.json");
        std::fs::write(path, serde_json::to_string(&blessed).unwrap()).unwrap();
    }

    assert!(
        failures.is_empty(),
        "{} of {} requests differ:\n\n{}",
        failures.len(),
        cases.len(),
        failures.join("\n\n")
    );
    assert_eq!(cases.len(), 492);
}
