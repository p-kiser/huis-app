use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Household, Note, NoteColor};

/// Messages are translation keys (resources/js/i18n/locales); the frontend translates them.
#[laravel::input(fills = Note)]
#[validate(authenticated)]
pub struct NoteInput {
    #[serde(default)]
    #[validate(max_length(200).message("errors.note.titleTooLong"))]
    pub title: String,
    #[serde(default)]
    #[validate(max_length(10000).message("errors.note.bodyTooLong"))]
    pub body: String,
    #[validate(invalid = "errors.note.color")]
    pub color: NoteColor,
}

/// All notes of the household. Membership is checked by `ensure_member`.
pub async fn index(household: Household) -> laravel::Result<Page> {
    let notes = Note::query()
        .filter(Note::household_id.eq(household.id))
        .order_by(Note::position)
        .latest(Note::created_at)
        .get()
        .await?;

    Ok(inertia::render("Notes/Index", props! { notes }))
}

pub async fn store(household: Household, Valid(input): Valid<NoteInput>) -> laravel::Result<Redirect> {
    create!(Note {
        household: &household,
        ..input
    })
    .await?;

    Ok(redirect!(index, &household))
}

/// `{note}` must belong to `{household}` (scope_bindings on the route group).
pub async fn update(household: Household, mut note: Note, Valid(input): Valid<NoteInput>) -> laravel::Result<Redirect> {
    update!(note { ..input }).await?;

    Ok(redirect!(index, &household))
}

#[laravel::input]
#[validate(authenticated)]
pub struct NoteOrder {
    /// The household's note IDs in their new order.
    #[validate(required, max_items(1000))]
    pub ids: Vec<i64>,
}

/// Saves the order after drag & drop: each note's position becomes its index.
/// Filtering by household means foreign IDs simply match no row. All or nothing,
/// so a failure halfway can't leave a half-saved order.
pub async fn reorder(household: Household, Valid(input): Valid<NoteOrder>) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        for (position, id) in input.ids.iter().enumerate() {
            Note::query()
                .filter(Note::household_id.eq(household.id))
                .filter(Note::id.eq(*id))
                .update()
                .position(position as i32)
                .await?;
        }

        Ok(())
    })
    .await?;

    Ok(redirect!(index, &household))
}

pub async fn destroy(household: Household, note: Note) -> laravel::Result<Redirect> {
    note.delete().await?;

    Ok(redirect!(index, &household))
}
