# Expenses

## Entries

- Expense: title, amount, date, category, payer, participants (default: all members)
- Split: equal between participants
- Transfer: expense of kind `transfer`, paid by the debtor, creditor as the only participant
- Edit and delete: creator or payer only (`CreatorOrPayer`, `src/models/ownership.rs`)
- List shows "recorded by" (creator ≠ payer) and "changed by" (`updated_by`, last editor ≠ creator)
- Delete: final

## Money

- Integers in Rappen (`bigint`): CHF 12.50 = `1250`
- Currency: CHF (`currency` column for later)
- Input: `12`, `12.5`, `12,50`, `1'234.50`; separators only between groups of three
- Maximum: CHF 1'000'000
- Split (`split_equally`, `src/expenses/money.rs`):
  - whole Rappen
  - remainder (≤ n−1 Rappen) one each: payer first, then by user ID
  - parts always sum to the amount
- Parts stored in `expense_parts`

## Balances

- Balance = paid − own parts, over all expenses and transfers
- Positive: others owe you
- Sum over a household: 0
- Never stored; computed in SQL per request (`household_balances`, `src/expenses/balances.rs`)
- Settle-up suggestions (`settle`):
  - largest debtor pays largest creditor, repeated
  - at most n−1 payments
  - opens the transfer form, prefilled, editable
- Expense list: one month (`?month=2026-12`), newest first

## Recurring expenses

- Template, monthly or yearly
- Due dates: day of the start date, Swiss calendar days
- Missing day → last day of the month (31st → 30 April)
- Created:
  - on save, for dates already due
  - nightly by `expenses:recurring`
- `generated_until`: continues from the last created date
  - missed runs caught up
  - deleted expenses stay deleted
- Backfill: at most one year
- Unique `(recurring_id, spent_on)`
- Template changes: future expenses only
- Template deleted: created expenses stay
- Owner of generated expenses: template creator

## Categories

- Fixed list in code (`Category`, `src/models/expense.rs`)
- Two levels, stored as one key: `food.groceries`
- Every group has an "other" category
- Labels and icons in the frontend
- Transfers: no category
