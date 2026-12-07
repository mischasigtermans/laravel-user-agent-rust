# Laravel User Agent for Rust

[![crates.io](https://img.shields.io/crates/v/laravel-user-agent-rust.svg?style=flat-square)](https://crates.io/crates/laravel-user-agent-rust)
[![docs.rs](https://img.shields.io/docsrs/laravel-user-agent-rust?style=flat-square)](https://docs.rs/laravel-user-agent-rust)

Laravel User Agent for Rust detects the browser, platform, device and robot behind a request in a [Laravel for Rust](https://laravel.com/rust) app.

Try it live on [mischa.sigtermans.me](https://mischa.sigtermans.me/project/laravel-user-agent-rust#demo).

## Installation

Requires Rust 1.99 and `laravel-rust` 0.2. PCRE2 is built from source, so the build needs a C compiler.

```sh
cargo add laravel-user-agent-rust
```

## Usage

Take a `UserAgent` as a handler argument:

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

Or build one with `UserAgent::from_headers(&headers)` or `UserAgent::from_user_agent(..)`:

```rust
use laravel_user_agent::{DeviceType, UserAgent};

let ua = UserAgent::from_user_agent(
    "Mozilla/5.0 (iPad; CPU OS 17_4_1 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.4 Mobile/15E148 Safari/604.1",
);

assert!(ua.is_mobile() && ua.is_tablet() && !ua.is_phone());
assert_eq!(ua.device_type(), DeviceType::Tablet);
assert_eq!(ua.device(), Some("iPad"));
assert_eq!(ua.browser(), Some("Safari"));
assert_eq!(ua.version("iPadOS").as_deref(), Some("17.4.1"));
assert_eq!(ua.version_number("iPadOS"), Some(17.41));
assert!(ua.is("safari"));

let bot = UserAgent::from_user_agent("Mozilla/5.0 (compatible; Googlebot/2.1; +http://www.google.com/bot.html)");

assert_eq!(bot.robot().as_deref(), Some("Googlebot"));
```

`languages()` reads `Accept-Language`, most preferred first: `nl-NL,nl;q=0.9,en;q=0.8` gives `["nl-nl", "nl", "en"]`.

## What it detects

- **Browsers:** Chrome, Safari, Firefox, Edge, Opera, Opera Mini, Samsung Internet, Yandex, Vivaldi, DuckDuckGo, UC Browser, Coc Coc, Huawei Browser, Mi Browser, Silk, Internet Explorer, and the in-app browsers of Facebook, Instagram and WeChat.
- **Platforms:** Windows, macOS, iOS, iPadOS, Android, HarmonyOS, ChromeOS, KaiOS, Ubuntu, Fedora, FreeBSD, OpenBSD and Linux.
- **Devices:** Apple, Samsung, Google, Xiaomi, OnePlus, Oppo, Huawei, Lenovo, Motorola, Sony and 13 more makers. Model codes tell phones from tablets.
- **Robots:** search engines, AI crawlers and agents, link previews, uptime monitors, headless browsers and HTTP clients.
- **TVs:** Android TV, Google TV, Fire TV, Apple TV and smart TVs are `DeviceType::Other`.
- **Headers:** `Sec-CH-UA-Mobile`, `From`, CloudFront's viewer headers, and the headers Opera Mini and proxies put the phone's user agent in.

The rules are plain Rust constants in `src/rules/`, written for devices from 2014 on.

## Limits

- Windows 11 says `Windows NT 10.0`, so it reads as Windows 10.
- An iPad in desktop mode sends a Mac user agent, so it's a Mac.
- Chrome on Android hides the model, so `device()` is often `None` there.
- An app's web view that names no browser is Safari, without a version.
- A robot that copies a browser's user agent exactly is a browser.
- `version_number` is for checks like `>= 17.0`, not for ordering: `17.10` and `17.1` are both `17.1`.

## License

MIT
