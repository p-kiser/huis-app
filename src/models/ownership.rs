use laravel::auth::Access;

use crate::models::User;

/// Entries that whoever recorded them and whoever paid may change: expenses, transfers
/// and recurring expenses. The one place for this rule; policies and UI props use it.
pub trait CreatorOrPayer {
    fn creator_id(&self) -> i64;
    fn payer_id(&self) -> i64;

    fn editable_by(&self, user: &User) -> bool {
        self.creator_id() == user.id || self.payer_id() == user.id
    }
}

/// The policy answer for a `CreatorOrPayer` entry: everyone else gets a 403.
pub fn creator_or_payer(user: &User, entry: &impl CreatorOrPayer) -> Access {
    if entry.editable_by(user) {
        Access::allow()
    } else {
        Access::deny("errors.expense.notYours")
    }
}
