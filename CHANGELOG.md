# Changelog

All notable changes to this project are documented in this file.

## Unreleased

**Changed**
- `device_type` is `Robot` for a robot, whatever device it claims to be.
- A TV, such as `Android TV`, `SMART-TV` or a Fire TV, is `Other`: not mobile, a tablet or a desktop.
- A CloudFront tablet viewer is mobile too.

**Fixed**
- `UserAgent` keeps only the headers detection reads, and its `Debug` shows the user agent alone, never cookies or credentials.
- Headers are cut to 500 bytes before the rules read them.
- Phone models and codenames such as `Capture+`, `Perla` and `htc_botdugls` are no longer robots.
- `HeadlessChrome` is Chrome and `OPiOS` is Opera Mini, not Safari.
- `CPH` model codes are Oppo, except the ones OnePlus uses.
- `languages` reads `Q=` in any case, and skips empty members and weights that aren't a number from 0 to 1 with at most three decimals.
- A version needs a digit, so `Chrome/...` has none, and iOS reads `17.4.1` as well as `17_4_1`.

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
