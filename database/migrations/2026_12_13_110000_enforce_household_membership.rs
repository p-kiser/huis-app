use laravel::db::AnyTransaction;

/// Everyone an expense, a template or a personal item names must be (or have been) a member
/// of its household. Memberships are never deleted (`left_at` instead), so former members
/// stay valid on old expenses; only deleting the household removes them, with its data.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // Tables with a household_id: composite foreign keys onto household_user's primary key.
    // NO ACTION (the default), not CASCADE: deleting a membership must not delete expenses.
    tx.schema()
        .alter("expenses", |table| {
            table
                .foreign(["household_id", "paid_by"])
                .references("household_user", ["household_id", "user_id"]);
            table
                .foreign(["household_id", "created_by"])
                .references("household_user", ["household_id", "user_id"]);
        })
        .await?;
    tx.schema()
        .alter("recurring_expenses", |table| {
            table
                .foreign(["household_id", "paid_by"])
                .references("household_user", ["household_id", "user_id"]);
            table
                .foreign(["household_id", "created_by"])
                .references("household_user", ["household_id", "user_id"]);
        })
        .await?;
    // NULL user_id (the shared list) isn't checked.
    tx.schema()
        .alter("items", |table| {
            table
                .foreign(["household_id", "user_id"])
                .references("household_user", ["household_id", "user_id"]);
        })
        .await?;

    // Join tables have no household_id, so a foreign key can't reach the membership:
    // a trigger checks it through the expense or template instead.
    for statement in [
        "CREATE FUNCTION expense_parts_member_check() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
             IF NOT EXISTS (
                 SELECT 1 FROM expenses
                 JOIN household_user ON household_user.household_id = expenses.household_id
                 WHERE expenses.id = NEW.expense_id AND household_user.user_id = NEW.user_id
             ) THEN
                 RAISE foreign_key_violation USING MESSAGE = format(
                     'user %s is not a member of the household of expense %s', NEW.user_id, NEW.expense_id
                 );
             END IF;
             RETURN NULL;
         END
         $$",
        "CREATE TRIGGER expense_parts_member AFTER INSERT OR UPDATE ON expense_parts
         FOR EACH ROW EXECUTE FUNCTION expense_parts_member_check()",
        "CREATE FUNCTION recurring_expense_participants_member_check() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
             IF NOT EXISTS (
                 SELECT 1 FROM recurring_expenses
                 JOIN household_user ON household_user.household_id = recurring_expenses.household_id
                 WHERE recurring_expenses.id = NEW.recurring_expense_id AND household_user.user_id = NEW.user_id
             ) THEN
                 RAISE foreign_key_violation USING MESSAGE = format(
                     'user %s is not a member of the household of recurring expense %s',
                     NEW.user_id, NEW.recurring_expense_id
                 );
             END IF;
             RETURN NULL;
         END
         $$",
        "CREATE TRIGGER recurring_expense_participants_member AFTER INSERT OR UPDATE ON recurring_expense_participants
         FOR EACH ROW EXECUTE FUNCTION recurring_expense_participants_member_check()",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
