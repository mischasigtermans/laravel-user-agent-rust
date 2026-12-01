//! `UserAgent` as a handler argument in a Laravel for Rust application.

use laravel::Application;
use laravel::config::Env;
use laravel::testing::MakesHttpRequests;
use laravel_user_agent::UserAgent;

async fn show(ua: UserAgent) -> String {
    format!(
        "{} {} on {} ({})",
        ua.browser().unwrap_or("-"),
        ua.browser()
            .and_then(|browser| ua.version(browser))
            .unwrap_or_default(),
        ua.platform().unwrap_or("-"),
        ua.device_type(),
    )
}

async fn robot(ua: UserAgent) -> String {
    ua.robot().unwrap_or_default()
}

fn app() -> Application {
    Application::configure()
        .replace_env(Env::from_iter([
            ("APP_KEY", "01234567890123456789012345678901"),
            ("APP_ENV", "testing"),
            ("SESSION_DRIVER", "memory"),
        ]))
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/", show);
                route.get("/robot", robot);
            });
        })
        .create()
}

#[laravel::test]
async fn handlers_take_the_agent_of_the_request() {
    let app = app();
    let safari = "Mozilla/5.0 (iPad; CPU OS 17_4 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.4 Mobile/15E148 Safari/604.1";

    let response = app.get("/").header("user-agent", safari).await;
    assert_eq!(response.text(), "Safari 17.4 on iPadOS (tablet)");

    let response = app
        .get("/robot")
        .header("from", "googlebot(at)googlebot.com")
        .await;
    assert_eq!(response.text(), "Googlebot");

    let response = app.get("/").await;
    assert_eq!(response.text(), "-  on - (desktop)");
}
