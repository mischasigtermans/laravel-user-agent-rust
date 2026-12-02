# Changelog

All notable changes to this project are documented in this file.

## Unreleased

**Changed**
- `device_type` is `Robot` for a robot, whatever device it claims to be.
- A TV, such as `Android TV`, `Google TV`, `SMART-TV`, a Fire TV or an Apple TV, is `Other`: not mobile, a tablet or a desktop.
- A tablet is mobile too, also a CloudFront tablet viewer.

**Fixed**
- `UserAgent` keeps only the headers detection reads, never cookies or credentials, and its `Debug` shows the browser, platform, device type and whether it's a robot, never the user agent itself or a robot's name.
- Header names match exactly, so a header named `user_agent` isn't `User-Agent`.
- The user agent headers and the headers robots name themselves in are kept from their first character after leading blanks, and only up to 500 bytes, also when several are joined, spaces included. Any other header detection reads, such as `Accept-Language`, is kept up to 1,000 bytes, and a language the cap cuts off is dropped. `Accept-Language` gives the same languages whether it's sent as one line or several.
- Phone models and codenames such as `Capture+`, `Perla` and `htc_botdugls` are no longer robots, while a product with a version in the model field, such as `ExampleBot/1.0`, still is.
- `ping` only makes a robot as a token of its own, such as `Ping/1.0`, or in a named monitor such as `NodePing`, so `Shopping/2.0` and the package `com.dianping.v1` aren't robots.
- A robot found only by its web address is named after the address's host, such as `Tweetedtimes.com`, not `Http`.
- `HeadlessChrome` is Chrome and `OPiOS` is Opera Mini, not Safari.
- `CPH` model codes name OnePlus or Oppo only when the code is one of theirs.
- `languages` reads `Q=` in any case, and skips a member that isn't a language range such as `en-US` or `*`, with at most one `q` weight from 0 to 1 with up to three decimals.
- A version is digits separated by single dots, so `Chrome/...` has none and `Chrome/1..2.` is `1`, and iOS reads `17.4.1` as well as `17_4_1`.

## [0.1.1] - 2026-12-02

**Changed**
- `languages` leaves out a language weighted `q=0`, which the browser refuses.

## [0.1.0] - 2026-12-01

User agent detection for Laravel for Rust.

**Added**
- `UserAgent`, taken as a handler argument or built with `from_headers` or `from_user_agent`.
- `is_mobile`, `is_tablet`, `is_phone`, `is_desktop`, `is_robot` and `device_type`.
- `browser`, `platform`, `device` and `robot`, which name what they found.
- `version`, `version_number`, `is` and `languages`.
- Detection rules for 19 browsers, 13 platforms, 23 device makers and robots, written for devices from 2014 on.
- `Sec-CH-UA-Mobile: ?1` marks a request as mobile, and `Sec-CH-UA` names headless browsers.
- Expected answers for 492 requests, checked by `cargo test`.
