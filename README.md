# Laravel User Agent for Rust

[![crates.io](https://img.shields.io/crates/v/laravel-user-agent-rust.svg?style=flat-square)](https://crates.io/crates/laravel-user-agent-rust)
[![docs.rs](https://img.shields.io/docsrs/laravel-user-agent-rust?style=flat-square)](https://docs.rs/laravel-user-agent-rust)

Browser, platform, device and robot detection from the user agent, for [Laravel for Rust](https://laravel.com/rust).

## Installation

Requires Rust 1.99 and `laravel-rust` 0.1. The regex engine is PCRE2, built from source, so the build needs a C compiler.

```sh
cargo add laravel-user-agent-rust
```

The crate is imported as `laravel_user_agent`. It has no service provider or config.

## Usage

Take a `UserAgent` as a handler argument. It reads the request's headers:

```rust
use laravel::prelude::*;
use laravel_user_agent::UserAgent;

async fn home(ua: UserAgent) -> String {
    if ua.is_robot() {
        return format!("Hello, {}", ua.robot().unwrap_or_default());
    }

    format!("{} on {}", ua.browser().unwrap_or("an unknown browser"), ua.platform().unwrap_or("an unknown platform"))
}

fn web(route: &mut Router) {
    route.get("/", home);
}
```

Outside a request, detect from a user agent string:

```rust
use laravel_user_agent::UserAgent;

let ua = UserAgent::from_user_agent(
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 14_4) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
);

assert_eq!(ua.browser(), Some("Chrome"));
assert_eq!(ua.platform(), Some("macOS"));
assert_eq!(ua.device(), Some("Mac"));
```

`UserAgent::from_headers(&headers)` detects from a `HeaderMap`, which also reads the headers some phones, proxies and CloudFront add.

### Device type

```rust
use laravel_user_agent::{UserAgent, DeviceType};

let ua = UserAgent::from_user_agent(
    "Mozilla/5.0 (iPad; CPU OS 17_4 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.4 Mobile/15E148 Safari/604.1",
);

assert!(ua.is_mobile());
assert!(ua.is_tablet());
assert!(!ua.is_phone());
assert!(!ua.is_desktop());
assert_eq!(ua.device_type(), DeviceType::Tablet);
```

`device_type()` is `Desktop`, `Phone`, `Tablet`, `Robot` or `Other`, and `as_str()` gives them in lowercase: `desktop`, `phone`, `tablet`, `robot` and `other`.

### Robots

```rust
use laravel_user_agent::UserAgent;

let ua = UserAgent::from_user_agent("Mozilla/5.0 (compatible; Googlebot/2.1; +http://www.google.com/bot.html)");

assert!(ua.is_robot());
assert_eq!(ua.robot().as_deref(), Some("Googlebot"));
```

A robot is a user agent that says what it is, with a word such as `bot`, `crawl` or `spider`, the name of an HTTP client such as `curl` or `python-requests`, or a web or email address, which browsers never send. `robot()` names it after the token that gave it away.

### Versions

```rust
use laravel_user_agent::UserAgent;

let ua = UserAgent::from_user_agent(
    "Mozilla/5.0 (iPhone; CPU iPhone OS 17_4_1 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.4 Mobile/15E148 Safari/604.1",
);

assert_eq!(ua.version("Safari").as_deref(), Some("17.4"));
assert_eq!(ua.version("iOS").as_deref(), Some("17.4.1"));
assert_eq!(ua.version_number("iOS"), Some(17.41));
```

`version` gives the version with dots, also where the user agent writes `17_4_1`. `version_number` gives it as a number: everything after the first dot becomes decimals, so `17.4.1` is `17.41`. Use it for a quick check such as `>= 17.0`, not for ordering versions: `17.10` and `17.1` are both `17.1`.

### Matching a rule by name

`is` matches any device, platform or browser rule by name, case-insensitively:

```rust
use laravel_user_agent::UserAgent;

let ua = UserAgent::from_user_agent(
    "Mozilla/5.0 (Linux; Android 10; SAMSUNG SM-G960F) AppleWebKit/537.36 (KHTML, like Gecko) \
     SamsungBrowser/12.0 Chrome/79.0.3945.136 Mobile Safari/537.36",
);

assert!(ua.is("Samsung"));
assert!(ua.is("Android"));
assert!(ua.is("chrome"));
assert!(!ua.is("iPhone"));
```

### Languages

```rust
use laravel::axum::http::{HeaderMap, HeaderValue};
use laravel_user_agent::UserAgent;

let mut headers = HeaderMap::new();
headers.insert("accept-language", HeaderValue::from_static("nl-NL,nl;q=0.9,en-US;q=0.8,en;q=0.7"));

assert_eq!(UserAgent::from_headers(&headers).languages(), ["nl-nl", "nl", "en-us", "en"]);
```

## What it knows

- **Browsers:** Chrome, Safari, Firefox, Edge, Opera, Opera Mini, Samsung Internet, Yandex, Vivaldi, DuckDuckGo, UC Browser, Coc Coc, Huawei Browser, Mi Browser, Silk, Internet Explorer and the in-app browsers of Facebook, Instagram and WeChat, each with its version where the user agent gives one.
- **Platforms:** Windows, macOS, iOS, iPadOS, Android, HarmonyOS, ChromeOS, KaiOS, Ubuntu, Fedora, FreeBSD, OpenBSD and Linux. The first eight come with their version where the user agent gives one; the rest come without.
- **Devices:** Apple, Samsung, Google, Xiaomi, OnePlus, Oppo, Realme, Vivo, Huawei and Honor, Lenovo, Motorola, Sony, Kindle and 10 more makers. A maker's model codes say whether it's a phone or a tablet: Samsung's `SM-P`, `SM-T` and `SM-X` are tablets, its other `SM-` codes are phones. Android browsers leave out `Mobile` on a tablet, which covers the makers the rules don't name.
- **Robots:** search engines, AI crawlers and agents (GPTBot, ClaudeBot, PerplexityBot, GoogleAgent-Mariner), link previews, uptime monitors, headless browsers and HTTP clients.
- **TVs:** `Android TV`, `Google TV`, `SMART-TV`, Fire TV models, Apple TV hardware and other TV markers make a request `Other`, even when the browser says `Mobile`.
- **Headers:** `User-Agent`, the headers Opera Mini and some proxies put the phone's own user agent in, `Sec-CH-UA-Mobile`, CloudFront's viewer headers, and `From` and `Sec-CH-UA` for robots that send no user agent.

The rules live in `src/rules/`, one file per kind, as plain Rust constants. Adding a maker or a robot is one line.

## Devices from 2014 on

The rules are written for devices from 2014 on. By then Symbian, BlackBerry OS 7, Windows Mobile, Palm, bada and MeeGo had ended, and almost every new smartphone ran Android or iOS. Older phones still count as mobile when their user agent says `Mobile`, `Windows Phone` or `BlackBerry`, but `platform()` and `device()` don't name them, and feature phones that only say `MIDP` count as desktop.

## Limits

A user agent only says what the browser chooses to say:

- Windows 11 reports itself as `Windows NT 10.0`, so `version("Windows")` is `10.0` on both.
- An iPad in Safari's default desktop mode sends a Mac user agent, so it's detected as a Mac.
- Chrome's reduced user agent on Android names no model (`Android 10; K`), so `device()` is `None` there.
- An app's web view, such as `AppleWebKit/605.1.15 (KHTML, like Gecko) Mobile/15E148`, is Safari without a version.
- A robot that pretends to be a browser, with no word, client or address that gives it away, is a browser.

## Testing

```sh
cargo test
```

`tests/detection.rs` checks what a change to the rules is most likely to break: which rule wins when several match, the tablet and robot heuristics, and the headers besides `User-Agent`.

`tests/answers.json` holds the expected answers for 492 requests: phones, tablets, desktops and 149 robots across most of the browsers, platforms and makers the rules know, and CloudFront, WAP and `Accept-Language` headers. After an intended change to the rules, `BLESS=1 cargo test --test answers` rewrites it; review the diff before you commit it.

## Credits

- [Mischa Sigtermans](https://github.com/mischasigtermans)

## License

MIT
