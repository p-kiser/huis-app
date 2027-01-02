use laravel::db::seeder;
use laravel::model::{create, joined};
use laravel::time::{ToSpan, civil};

use crate::expenses::month::Month;
use crate::expenses::recurrence::{self, Interval};
use crate::models::{
    Category, Expense, ExpenseKind, Household, Item, Membership, Note, NoteColor, RecurringExpense, Role, User,
};

/// A household to look around in: two members, lists, notes, expenses over two months,
/// a transfer and a monthly template. Dates are relative to today. Skipped if the
/// household exists already, so it can run again.
#[seeder(without_events)]
pub async fn demo() -> laravel::Result<()> {
    if Household::first_where(Household::slug.eq("demo")).await?.is_some() {
        return Ok(());
    }

    let household = create!(Household {
        slug: "demo",
        name: "Demo-WG",
    })
    .await?;
    let bud = create!(User::factory() {
        name: "Bud Spencer",
        email: "bud.spencer@huis.lu",
    })
    .await?;
    let terence = create!(User::factory() {
        name: "Terence Hill",
        email: "terence.hill@huis.lu",
    })
    .await?;
    household
        .members()
        .attach((&bud, joined!(Membership { role: Role::Owner })))
        .await?;
    household.members().attach(&terence).await?;

    for (name, amount, owner) in [
        ("Speck", 1, None),
        ("Bohnen", 4, None),
        ("Zwiebeln", 2, None),
        ("Bier", 6, None),
        ("Bratpfanne", 1, Some(&bud)),
        ("Hufeisen", 4, Some(&terence)),
    ] {
        create!(Item {
            household: &household,
            user_id: owner.map(|user| user.id),
            name,
            amount,
        })
        .await?;
    }

    for (position, (title, body, color)) in [
        (
            "Wochenplan",
            "- **Mo** Bohnen mit Speck\n- **Mi** Bohnen ohne Speck\n- **Fr** Pizza",
            NoteColor::Yellow,
        ),
        (
            "Abfall",
            "Kehricht: Dienstag\nPapier: jeden 2. Donnerstag",
            NoteColor::Green,
        ),
        (
            "Fürs Wochenende",
            "1. Pferd beschlagen\n2. *Saloon* meiden",
            NoteColor::Blue,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        create!(Note {
            household: &household,
            title,
            body,
            color,
            position: position as i32,
        })
        .await?;
    }

    let today = recurrence::today()?;
    let both: &[User] = &[bud.clone(), terence.clone()];
    let bud_only: &[User] = std::slice::from_ref(&bud);
    let terence_only: &[User] = std::slice::from_ref(&terence);

    // (days ago, title, Rappen, category, paid by, recorded by, shared by)
    #[rustfmt::skip]
    let expenses = [
        (0, "Wocheneinkauf", 8_740, Category::FoodGroceries, &bud, &bud, both),
        (2, "Pizzeria", 6_400, Category::FoodRestaurants, &terence, &terence, both),
        (3, "Bier", 2_450, Category::FoodDrinks, &bud, &bud, bud_only),
        (5, "Runde im Saloon", 4_500, Category::LeisureGoingOut, &bud, &terence, both),
        (8, "Benzin", 9_230, Category::TransportFuel, &terence, &terence, both),
        (11, "Putzmittel", 1_890, Category::HomeSupplies, &bud, &bud, both),
        (14, "Kino", 1_900, Category::LeisureGoingOut, &terence, &terence, terence_only),
        (33, "Grosseinkauf", 15_675, Category::FoodGroceries, &bud, &bud, both),
        (38, "Apotheke", 3_260, Category::HealthPharmacy, &terence, &terence, terence_only),
        (45, "Stromrechnung", 11_820, Category::UtilitiesElectricity, &bud, &bud, both),
    ];

    for (days_ago, title, amount, category, payer, recorder, participants) in expenses {
        let expense = create!(Expense {
            household: &household,
            kind: ExpenseKind::Expense,
            title,
            amount,
            spent_on: today.saturating_sub(days_ago.days()),
            category: Some(category),
            paid_by: payer.id,
            created_by: recorder.id,
        })
        .await?;
        expense.split_between(participants).await?;
    }

    let transfer = create!(Expense {
        household: &household,
        kind: ExpenseKind::Transfer,
        title: "",
        amount: 5_000,
        spent_on: today.saturating_sub(30.days()),
        category: None::<Category>,
        paid_by: terence.id,
        created_by: terence.id,
    })
    .await?;
    transfer.split_between(bud_only).await?;

    // Started two months ago: its expenses so far are created right away.
    let mut internet = create!(RecurringExpense {
        household: &household,
        title: "Internet",
        amount: 4_990,
        category: Category::UtilitiesInternet,
        paid_by: bud.id,
        created_by: bud.id,
        interval: Interval::Monthly,
        starts_on: Month::of(today).previous().previous().first_day(),
        ends_on: None::<civil::Date>,
    })
    .await?;
    internet.participants().attach(&bud).await?;
    internet.participants().attach(&terence).await?;
    internet.generate_due(today).await?;

    Ok(())
}
