use laravel::console::{Console, command};

use crate::models::RecurringExpense;

/// Create the due recurring expenses (runs every night, see `schedule` in mod.rs).
/// Safe to run again: it only creates what wasn't created yet.
#[command("expenses:recurring")]
pub async fn create_recurring_expenses(console: &mut Console) -> laravel::Result<u8> {
    // Due dates are calendar days in Switzerland, whatever the server's time zone.
    let today = laravel::now().in_tz("Europe/Zurich")?.date();
    let mut created = 0;

    for mut recurring in RecurringExpense::query().get().await? {
        created += recurring.generate_due(today).await?;
    }

    console.success(format!("{created} recurring expense(s) created for {today}."));

    Ok(0)
}
