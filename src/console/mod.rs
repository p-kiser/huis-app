mod create_user;
mod households;
mod recurring;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    // Times are UTC: 02:00 is 03:00 or 04:00 in Switzerland, after midnight either way.
    schedule.command("expenses:recurring").daily_at("02:00");
}
