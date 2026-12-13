//! Who may pay or share an expense.

use serde::Serialize;

use crate::models::{Expense, Household, User};

/// A member as the expense pages need it: for names in the list, "paid by" and "who shares".
#[derive(Serialize)]
pub struct Member {
    pub id: i64,
    /// Empty for a deleted account.
    pub name: String,
    /// False for a former member: still named on old expenses, not offered for new ones.
    pub active: bool,
}

/// The household's members, former ones included.
pub async fn members_of(household: &Household) -> laravel::Result<Vec<Member>> {
    Ok(household
        .all_members()
        .joined()
        .get()
        .await?
        .into_iter()
        .map(|member| Member {
            id: member.id,
            active: member.join.left_at.is_none(),
            name: member.model.name,
        })
        .collect())
}

/// Who may pay or share an expense: the active members, and on an existing expense also
/// the former members already on it (so it can still be corrected).
pub async fn eligible(household: &Household, existing: Option<&Expense>) -> laravel::Result<Vec<User>> {
    let mut on_it = Vec::new();
    if let Some(expense) = existing {
        on_it.push(expense.paid_by);
        on_it.extend(expense.participants().get().await?.iter().map(|user| user.id));
    }

    Ok(household
        .all_members()
        .joined()
        .get()
        .await?
        .into_iter()
        .filter(|member| member.join.left_at.is_none() || on_it.contains(&member.id))
        .map(|member| member.model)
        .collect())
}

/// The participants among `eligible`, or `None` if the payer or a participant isn't one of them.
pub fn sharing(eligible: Vec<User>, paid_by: i64, participant_ids: &[i64]) -> Option<Vec<User>> {
    let known = |id: &i64| eligible.iter().any(|member| member.id == *id);
    if !known(&paid_by) || !participant_ids.iter().all(known) {
        return None;
    }

    Some(
        eligible
            .into_iter()
            .filter(|member| participant_ids.contains(&member.id))
            .collect(),
    )
}
