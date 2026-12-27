# Changelog

## [0.4.0] - 2026-12-27

**Changed**
- Requires laravel-rust 0.7.

## [0.3.0] - 2026-12-04

**Changed**
- Requires laravel-rust 0.2.

## [0.2.0] - 2026-12-02

**Changed**
- A robot's `device_type` is `Robot`, whatever device it claims.
- TVs, such as Android TV, Fire TV and Apple TV, are `Other`, even when they say `Mobile`.
- A tablet is mobile too.

**Fixed**
- `Debug` shows only what was detected, never the user agent or a robot's name.
- `UserAgent` keeps only the headers it reads, never cookies or credentials.
- Phone models such as `Capture+` and `Perla`, and apps such as `Shopping/2.0`, are no longer robots.
- A robot found by its web address is named after the host, not `Http`.
- `HeadlessChrome` is Chrome and `OPiOS` is Opera Mini, not Safari.
- `CPH` model codes name OnePlus or Oppo only when the code is one of theirs.
- `languages` skips malformed entries and reads a header split over several lines the same as one.
- iOS versions read `17.4.1` as well as `17_4_1`.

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
