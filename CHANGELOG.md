# Changelog

All notable changes to this project are documented in this file.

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
