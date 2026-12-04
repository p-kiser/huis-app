use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::Household;

/// The colors a note can have. Stored by name ("yellow"); the frontend maps
/// names to actual colors, so a theme can change them without a migration.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum NoteColor {
    #[default]
    Yellow,
    Pink,
    Green,
    Blue,
    Purple,
    Gray,
}

#[model]
pub struct Note {
    pub id: i64,
    pub household_id: i64,
    #[default]
    pub title: String,
    #[default]
    pub body: String,
    #[default]
    pub color: NoteColor,
    #[default]
    pub position: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub household: BelongsTo<Household>,
}

#[factory(Note)]
pub struct NoteFactory;

impl NoteFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Note> {
        create!(Note {
            household: Household::factory(),
            title: fake.word(),
            body: fake.sentence(),
        })
    }
}
