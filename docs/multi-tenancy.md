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
              role                │
                                  ├──< items              (user_id set: personal item)
                                  ├──< notes
                                  ├──< expenses ──< expense_parts >── users
                                  └──< recurring_expenses
```

- `household_id`: `NOT NULL`, foreign key, cascade delete
- `household_user.role`: `owner` or `member`

## Isolation

Applied per route group (`src/routes/web.rs`):

1. `ensure_member` middleware: non-members get 404
2. `scope_bindings()`: `{note}`, `{expense}`, … must belong to `{household}`, otherwise 404
3. Queries through household relations (`household.notes()`), never by ID alone
4. Request body IDs: foreign note IDs match nothing; non-member payer or participant fails validation

Within a household:

- Personal items: owner only
- Expenses, transfers, recurring expenses: creator or payer only

## Management

- No sign-up
- Console commands, see [README](../README.md#households-and-users)
