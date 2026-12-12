use laravel::config::Section;

/// healthchecks.io ping URLs (`https://hc-ping.com/<uuid>`), one check per task. Optional:
/// without one, nothing is reported (local development, tests).
#[derive(Clone, Debug, Section)]
pub struct Monitoring {
    /// The nightly `expenses:recurring`.
    #[env("RECURRING_PING_URL")]
    pub recurring_ping_url: Option<String>,
}
