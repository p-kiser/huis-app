# Multi-tenancy

- Tenant: household
- A user can be in several households
- Every record belongs to exactly one household

## Household in the URL

```
/sunny-house/lists
/sunny-house/notes
/sunny-house/expenses?month=2026-12
```

- First path segment: household slug
- No "current household" in the session
- Switching households: a link
- Separate offline caches per household (different URLs)
- `/` redirects to the first household (alphabetical)

Slugs:

- Generated from the name: `Hüsli Bärn` → `huesli-baern`
- Unchanged on rename
- Reserved: the app's own top-level paths (`login`, `profile`, `build`, `up`, …), checked by a test

## Data model

```
users ──< household_user >── households
           role, left_at          │
                                  ├──< items              (user_id set: personal item)
                                  ├──< notes
                                  ├──< expenses ──< expense_parts >── users
                                  └──< recurring_expenses
```

- `household_id`: `NOT NULL`, foreign key, cascade delete
- `household_user.role`: `owner` or `member` (check constraint)
- `household_user.left_at`: set on leave or removal; rows are never deleted
- Payer, creator, last editor, participants, personal item owner: must have a `household_user` row
  (active or former) in the record's household
  - `expenses`, `recurring_expenses`, `items`: composite foreign keys onto `household_user`
  - `expense_parts`, `recurring_expense_participants`: trigger (no `household_id` column)
  - Not re-checked: parts when an expense's `household_id` changes

## Isolation

Applied per route group (`src/routes/web.rs`):

1. `ensure_member` middleware: non-members get 404
2. `scope_bindings()`: `{note}`, `{expense}`, … must belong to `{household}`, otherwise 404
3. Queries through household relations (`household.notes()`), never by ID alone
4. Request body IDs: foreign note IDs match nothing; non-member payer or participant fails validation
5. Database: see data model; refuses what 4 would let through

Within a household:

- Personal items: owner only
- Expenses, transfers, recurring expenses: creator or payer only

## Membership

- Active: `left_at IS NULL`; only active members open the household or appear in forms
- Former members: stay on old expenses, marked in the list
- Roles:
  - owner: rename, delete the household, change roles, remove members
  - member: leave
  - at least one owner per household
- Leave or removal:
  - balances unchanged
  - deleted: personal items, recurring expenses paid by them, recurring expenses shared by nobody else
  - refused: only member, last owner
- Delete household: owners, confirmed by typing its name; cascades everything
- Delete account (`/profile`):
  - households where they're the only member: deleted
  - other households: left
  - refused while they're the last owner of a household with other members
  - user row stays, anonymized (empty name, `deleted-{id}@users.invalid`, random password)

## Management

- No sign-up
- Create households and users, add members: console commands, see
  [README](../README.md#households-and-users)
- Everything else: household settings page (`/{household}/settings`)
