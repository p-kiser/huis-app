mod support;

use app::expenses::balances::household_balances;
use app::models::{Household, Item, Membership, RecurringExpense, Role, User};
use laravel::model::{create, joined};
use laravel::testing::prelude::*;

use support::household_with_member;

/// A household with an owner (the one acting) and a member.
async fn household_with_owner() -> laravel::Result<(Household, User, User)> {
    let household = Household::factory().create().await?;
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    household
        .members()
        .attach((&owner, joined!(Membership { role: Role::Owner })))
        .await?;
    household.members().attach(&member).await?;

    Ok((household, owner, member))
}

// --- Settings page --------------------------------------------------------------

#[laravel::test]
async fn members_see_the_settings_page(app: Application) -> laravel::Result<()> {
    let (household, owner, member) = household_with_owner().await?;

    app.get(format!("/{}/settings", household.slug))
        .acting_as(&member)
        .await
        .assert_inertia()
        .component("Households/Edit")
        .has_count("members", 2)
        .equals("is_owner", false);
    app.get(format!("/{}/settings", household.slug))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("is_owner", true);

    Ok(())
}

#[laravel::test]
async fn outsiders_get_a_404(app: Application) -> laravel::Result<()> {
    let (household, _, _) = household_with_owner().await?;
    let outsider = User::factory().create().await?;

    app.get(format!("/{}/settings", household.slug))
        .acting_as(&outsider)
        .await
        .assert_not_found();

    Ok(())
}

// --- Rename and delete ------------------------------------------------------------

#[laravel::test]
async fn an_owner_renames_the_household(app: Application) -> laravel::Result<()> {
    let (household, owner, _) = household_with_owner().await?;

    app.put(format!("/{}/settings", household.slug))
        .acting_as(&owner)
        .form([("name", "  Hüsli  ")])
        .await
        .assert_redirect_to(format!("/{}/settings", household.slug));

    app.assert_database_has(
        "households",
        json!({ "id": household.id, "name": "Hüsli", "slug": household.slug }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn members_may_not_rename_or_delete_the_household(app: Application) -> laravel::Result<()> {
    let (household, _, member) = household_with_owner().await?;

    app.put(format!("/{}/settings", household.slug))
        .acting_as(&member)
        .form([("name", "Mine now")])
        .await
        .assert_forbidden();
    app.delete(format!("/{}", household.slug))
        .acting_as(&member)
        .form([("name", household.name.as_str())])
        .await
        .assert_forbidden();

    app.assert_database_has("households", json!({ "id": household.id, "name": household.name }))
        .await;

    Ok(())
}

#[laravel::test]
async fn deleting_a_household_needs_its_name(app: Application) -> laravel::Result<()> {
    let (household, owner, _) = household_with_owner().await?;

    app.delete(format!("/{}", household.slug))
        .acting_as(&owner)
        .form([("name", "something else")])
        .await
        .assert_invalid_in("deleteHousehold", &["name"]);

    app.assert_model_exists(&household).await;

    Ok(())
}

#[laravel::test]
async fn an_owner_deletes_the_household_with_everything_in_it(app: Application) -> laravel::Result<()> {
    let (household, owner, _) = household_with_owner().await?;
    let item = Item::factory().for_(Item::household, &household).create().await?;

    app.delete(format!("/{}", household.slug))
        .acting_as(&owner)
        .form([("name", household.name.as_str())])
        .await
        .assert_redirect_to("/");

    app.assert_model_missing(&household).await;
    app.assert_model_missing(&item).await;
    app.assert_database_missing("household_user", json!({ "household_id": household.id }))
        .await;

    Ok(())
}

// --- Leave and remove -------------------------------------------------------------

#[laravel::test]
async fn a_member_leaves(app: Application) -> laravel::Result<()> {
    let (household, _, member) = household_with_owner().await?;
    let (other, _) = household_with_member().await?;
    other.members().attach(&member).await?;

    app.delete(format!("/{}/members/{}", household.slug, member.id))
        .acting_as(&member)
        .await
        .assert_redirect_to("/");

    // The membership row stays, marked as left.
    assert!(
        household
            .all_members()
            .joined()
            .find(member.id)
            .await?
            .unwrap()
            .join
            .left_at
            .is_some()
    );
    app.get(format!("/{}/lists", household.slug))
        .acting_as(&member)
        .await
        .assert_not_found();
    app.get(format!("/{}/lists", other.slug))
        .acting_as(&member)
        .await
        .assert_inertia()
        .has_count("households", 1);

    Ok(())
}

#[laravel::test]
async fn leaving_keeps_the_balances(app: Application) -> laravel::Result<()> {
    let (household, owner, member) = household_with_owner().await?;
    app.post(format!("/{}/expenses", household.slug))
        .acting_as(&owner)
        .json(json!({
            "title": "Migros",
            "amount": "40",
            "spent_on": "2026-12-05",
            "category": "food.groceries",
            "paid_by": owner.id,
            "participants": [owner.id, member.id],
        }))
        .await
        .assert_redirect();
    let before = household_balances(household.id).await?;

    household.remove(&member).await?;

    assert_eq!(household_balances(household.id).await?, before);
    assert_eq!(before.get(&member.id), Some(&-2000));

    Ok(())
}

#[laravel::test]
async fn leaving_removes_the_personal_list_and_recurring_parts(app: Application) -> laravel::Result<()> {
    let (household, owner, member) = household_with_owner().await?;
    let personal = create!(Item::factory() {
        household: &household,
        user_id: Some(member.id),
    })
    .await?;
    let shared = Item::factory().for_(Item::household, &household).create().await?;
    let recurring = |payer: &User| {
        RecurringExpense::factory()
            .for_(RecurringExpense::household, &household)
            .for_(RecurringExpense::payer, payer)
            .for_(RecurringExpense::creator, payer)
    };
    // Paid by the member: deleted.
    let paid_by_member = recurring(&member).create().await?;
    paid_by_member.participants().sync([&owner, &member]).await?;
    // Shared by both: the member drops out.
    let shared_rent = recurring(&owner).create().await?;
    shared_rent.participants().sync([&owner, &member]).await?;
    // Shared by the member alone: nobody left, deleted.
    let only_member = recurring(&owner).create().await?;
    only_member.participants().sync([&member]).await?;

    household.remove(&member).await?;

    app.assert_model_missing(&personal).await;
    app.assert_model_exists(&shared).await;
    app.assert_model_missing(&paid_by_member).await;
    app.assert_model_missing(&only_member).await;
    let participants = shared_rent.participants().get().await?;
    assert_eq!(participants.iter().map(|user| user.id).collect::<Vec<_>>(), [owner.id]);

    Ok(())
}

#[laravel::test]
async fn the_last_owner_cannot_leave(app: Application) -> laravel::Result<()> {
    let (household, owner, _) = household_with_owner().await?;

    app.delete(format!("/{}/members/{}", household.slug, owner.id))
        .acting_as(&owner)
        .await
        .assert_invalid_messages(&[("member", "errors.household.lastOwner")]);

    assert!(household.has_member(&owner).await?);

    Ok(())
}

#[laravel::test]
async fn the_only_member_cannot_leave(app: Application) -> laravel::Result<()> {
    let (household, user) = household_with_member().await?;

    app.delete(format!("/{}/members/{}", household.slug, user.id))
        .acting_as(&user)
        .await
        .assert_invalid_messages(&[("member", "errors.household.onlyMember")]);

    assert!(household.has_member(&user).await?);

    Ok(())
}

#[laravel::test]
async fn an_owner_removes_a_member(app: Application) -> laravel::Result<()> {
    let (household, owner, member) = household_with_owner().await?;

    app.delete(format!("/{}/members/{}", household.slug, member.id))
        .acting_as(&owner)
        .await
        .assert_redirect_to(format!("/{}/settings", household.slug));

    assert!(!household.has_member(&member).await?);

    Ok(())
}

#[laravel::test]
async fn members_may_not_remove_others(app: Application) -> laravel::Result<()> {
    let (household, owner, member) = household_with_owner().await?;

    app.delete(format!("/{}/members/{}", household.slug, owner.id))
        .acting_as(&member)
        .await
        .assert_forbidden();

    assert!(household.has_member(&owner).await?);

    Ok(())
}

#[laravel::test]
async fn only_active_members_of_the_household_can_be_addressed(app: Application) -> laravel::Result<()> {
    let (household, owner, member) = household_with_owner().await?;
    let (_, stranger) = household_with_member().await?;
    household.remove(&member).await?;

    for user in [&stranger, &member] {
        app.delete(format!("/{}/members/{}", household.slug, user.id))
            .acting_as(&owner)
            .await
            .assert_not_found();
    }

    Ok(())
}

// --- Roles ------------------------------------------------------------------------

#[laravel::test]
async fn an_owner_promotes_and_demotes(app: Application) -> laravel::Result<()> {
    let (household, owner, member) = household_with_owner().await?;

    app.put(format!("/{}/members/{}", household.slug, member.id))
        .acting_as(&owner)
        .form([("role", "owner")])
        .await
        .assert_redirect_to(format!("/{}/settings", household.slug));
    assert!(household.is_owned_by(&member).await?);

    // Two owners now: the first may step down.
    app.put(format!("/{}/members/{}", household.slug, owner.id))
        .acting_as(&owner)
        .form([("role", "member")])
        .await
        .assert_redirect();
    assert!(!household.is_owned_by(&owner).await?);

    Ok(())
}

#[laravel::test]
async fn the_last_owner_cannot_step_down(app: Application) -> laravel::Result<()> {
    let (household, owner, _) = household_with_owner().await?;

    app.put(format!("/{}/members/{}", household.slug, owner.id))
        .acting_as(&owner)
        .form([("role", "member")])
        .await
        .assert_invalid(&["role"]);

    assert!(household.is_owned_by(&owner).await?);

    Ok(())
}

#[laravel::test]
async fn members_may_not_change_roles(app: Application) -> laravel::Result<()> {
    let (household, _, member) = household_with_owner().await?;

    app.put(format!("/{}/members/{}", household.slug, member.id))
        .acting_as(&member)
        .form([("role", "owner")])
        .await
        .assert_forbidden();

    assert!(!household.is_owned_by(&member).await?);

    Ok(())
}

#[laravel::test]
async fn a_former_member_is_added_again(app: Application) -> laravel::Result<()> {
    let (household, _, member) = household_with_owner().await?;
    household.remove(&member).await?;

    app.command(&format!("household:add-user {} {}", household.slug, member.email))
        .await
        .assert_successful();

    assert!(household.has_member(&member).await?);
    app.assert_database_count("household_user", 2).await;

    Ok(())
}
