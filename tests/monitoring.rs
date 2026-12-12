use app::config::Monitoring;
use app::monitoring::ping;
use laravel::config::Env;
use laravel::http::client;
use laravel::testing::prelude::*;

const URL: &str = "https://hc-ping.com/0b8e4c3a-check";

#[laravel::test]
async fn a_successful_run_pings_the_check_with_its_output(_app: Application) {
    let http = client::fake();

    ping(URL, true, "3 recurring expense(s) created.".into()).await;

    http.assert_sent(|request| {
        request.method() == "POST" && request.url() == URL && request.body() == b"3 recurring expense(s) created."
    });
}

#[laravel::test]
async fn a_failed_run_pings_fail(_app: Application) {
    let http = client::fake();

    ping(URL, false, "Recurring expense 7 failed\nexit code 1".into()).await;

    http.assert_sent(|request| request.url() == format!("{URL}/fail"));
    http.assert_sent_count(1);
}

#[laravel::test]
async fn an_unreachable_healthchecks_io_is_not_an_error(_app: Application) {
    let http = client::fake().with("hc-ping.com/*", client::failed_connection());

    ping(URL, true, String::new()).await;

    // Three attempts, then given up quietly.
    http.assert_sent_count(3);
}

#[laravel::test]
async fn a_long_output_is_cut(_app: Application) {
    let http = client::fake();

    ping(URL, true, "ä".repeat(10_000)).await;

    http.assert_sent(|request| request.body().len() == 10_000);
}

#[test]
fn the_ping_url_comes_from_the_environment() {
    assert_eq!(Monitoring::from_env(&Env::default()).recurring_ping_url, None);

    let env = Env::from_iter([("RECURRING_PING_URL", URL)]);
    assert_eq!(Monitoring::from_env(&env).recurring_ping_url.as_deref(), Some(URL));
}
