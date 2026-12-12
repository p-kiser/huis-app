//! Reports the nightly task to [healthchecks.io](https://healthchecks.io), which alerts when it
//! fails, and also when it doesn't report at all (scheduler stuck, server gone). The backups and
//! the uptime check report there the same way, from the server (huis-infra).

use std::path::PathBuf;

use laravel::config::Section;
use laravel::event::Event;
use laravel::http::client;
use laravel::schedule::TaskResult;
use laravel::time::ToSpan;

use crate::config::Monitoring;

/// healthchecks.io keeps up to 100 kB per ping; the output is a few lines.
const MAX_BODY: usize = 10_000;

/// Where `expenses:recurring` writes its output, sent along with the ping. Without an output
/// file, the scheduler discards it. `/tmp` is the only writable place in the container.
pub fn recurring_output() -> PathBuf {
    std::env::temp_dir().join("expenses-recurring.log")
}

pub async fn report_recurring(result: Event<TaskResult>, monitoring: Section<Monitoring>) {
    if let Some(url) = &monitoring.recurring_ping_url {
        ping(url, result.succeeded(), report(&result).await).await;
    }
}

/// The task's output, and on failure why (such as "the process exited with status 1").
async fn report(result: &TaskResult) -> String {
    let mut report = match &result.output {
        Some(output) => output
            .text()
            .await
            .unwrap_or_else(|error| format!("(no output: {error})")),
        None => String::new(),
    };

    if let Some(error) = &result.error {
        report.push_str(&format!("\n\n{error}"));
    }

    report.trim().to_owned()
}

/// Pings `url` on success and `url/fail` on failure, with `body` as the ping's log entry.
/// A ping that doesn't get through is logged and otherwise ignored: it must not fail the task,
/// and healthchecks.io alerts anyway when no ping arrives in time.
pub async fn ping(url: &str, succeeded: bool, mut body: String) {
    let url = if succeeded {
        url.to_owned()
    } else {
        format!("{}/fail", url.trim_end_matches('/'))
    };
    body.truncate(body.floor_char_boundary(MAX_BODY));

    let sent = client::post(url)
        .body(body, "text/plain; charset=utf-8")
        .timeout(10.seconds())
        .retry(3, 5.seconds())
        .await;

    // Not the error itself: it contains the URL, and whoever has the URL can send pings.
    if sent.is_err() {
        tracing::warn!("couldn't report to healthchecks.io");
    }
}
