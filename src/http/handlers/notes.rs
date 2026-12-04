use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Household, Note, NoteColor};

#[laravel::input(fills = Note)]
#[validate(authenticated)]
pub struct NoteInput {
    #[serde(default)]
    #[validate(max_length(200))]
    pub title: String,
    #[serde(default)]
    #[validate(max_length(10000))]
    pub body: String,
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

/// `{note}` must belong to `{household}` (scope_bindings on the route).
pub async fn update(household: Household, mut note: Note, Valid(input): Valid<NoteInput>) -> laravel::Result<Redirect> {
    update!(note { ..input }).await?;

    Ok(redirect!(index, &household))
}

pub async fn destroy(household: Household, note: Note) -> laravel::Result<Redirect> {
    note.delete().await?;

    Ok(redirect!(index, &household))
}
