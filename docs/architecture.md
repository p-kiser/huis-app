# Architecture

## Stack

- Backend: [Laravel for Rust](https://laravel.com/blog/introducing-laravel-for-rust) (Axum, Tokio), one binary
- Frontend: React 19, TypeScript, Tailwind, Vite+
- Glue: [Inertia](https://inertiajs.com), no JSON API
- Database: PostgreSQL

## Request flow

```
Browser ──HTTPS──▶ Caddy ──HTTP──▶ huis-app ──▶ PostgreSQL
                                     │
                                     ├─ middleware: session, auth, CSRF, CSP, Inertia
                                     ├─ route → handler
                                     └─ Inertia response: page component + props
```

- First request: HTML with embedded props
- Navigation: JSON props only
- Forms: post to the same routes; validation errors as props

## Backend

| Path | Contents |
|---|---|
| `src/app.rs` | migrations, auth, routing, middleware |
| `src/routes/web.rs` | routes |
| `src/http/handlers/` | one module per resource; `index`, `store`, `update`, `destroy` |
| `src/http/middleware/` | membership, CSP, shared Inertia props |
| `src/models/` | models, factories, policies |
| `src/expenses/` | expense domain: `money`, `balances`, `month`, `recurrence` (pure functions), `members` (who may pay or share) |
| `src/console/` | console commands, schedule |
| `database/migrations/` | forward-only migrations |

- Handlers: load, authorize, call domain logic, respond
- Domain rules without database access: pure functions, unit tested

## Frontend

| Path | Contents |
|---|---|
| `resources/js/pages/` | Inertia pages |
| `resources/js/components/` | shared components |
| `resources/js/lib/` | logic without UI |
| `resources/js/i18n/locales/` | translations |

- Languages: de-CH, en-US, sq-XK, apc (right-to-left)
- Server sends translation keys only
- Themes: light, dark, fancy; browser default until chosen
- Mobile first: bottom tab bar, installable PWA

## Features

- Lists: household shopping list, personal list per member
- Notes: colored cards, Markdown subset, drag and drop order
- Expenses: see [expenses](expenses.md)
- Scope: see [multi-tenancy](multi-tenancy.md)

## Offline

Service worker (`public/sw.js`):

- Lists and notes: network first, 4 s timeout, then cache
- Built assets: cache first (hashed names)
- Read-only; writes need the server

## Background jobs

- Scheduler: `expenses:recurring`, nightly
- Each run reported to healthchecks.io

## Production

- Docker image, built and deployed by GitHub Actions on push to `master`
- Docker Compose on one VM:

| Service | Role |
|---|---|
| `caddy` | HTTPS, automatic certificates, security headers; only public container |
| `app` | web server |
| `scheduler` | same image, `schedule:work` |
| `migrate` | migrations before each deploy |
| `db` | PostgreSQL |

- Infrastructure: `huis-infra` repository
- Migrations compatible with the previous release, see [README](../README.md#migrations-stay-compatible-with-the-previous-release)

## Tests

- `cargo test`
- Unit tests next to the code
- Feature tests in `tests/`: HTTP requests against the app, test database, one file per feature
- Cross-household access tests per feature
