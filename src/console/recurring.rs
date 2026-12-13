use laravel::console::{Console, command};

use crate::expenses::recurrence;
use crate::models::RecurringExpense;

/// Create the due recurring expenses (runs every night, see `schedule` in mod.rs).
/// Safe to run again: it only creates what wasn't created yet. A template that fails is
/// reported and skipped, so it can't hold up the others; the exit code is 1 then.
#[command("expenses:recurring")]
pub async fn create_recurring_expenses(console: &mut Console) -> laravel::Result<u8> {
    let today = recurrence::today()?;
    let mut created = 0;
    let mut failed = 0;

    for mut recurring in RecurringExpense::query().get().await? {
        match recurring.generate_due(today).await {
            Ok(count) => created += count,
            Err(error) => {
                failed += 1;
                tracing::error!(recurring_id = recurring.id, %error, "recurring expense failed");
                console.error(format!("Recurring expense {} failed: {error}", recurring.id));
            }
        }
    }

    console.success(format!("{created} recurring expense(s) created for {today}."));

    Ok(if failed == 0 { 0 } else { 1 })
}
