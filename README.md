# huis

Household web app: shopping lists, notes and shared expenses. A personal learning project built with [Laravel Rust](https://laravel.com/blog/introducing-laravel-for-rust) (beta).

## Stack

- **Backend:** Laravel Rust (Axum + Tokio), compiled into a single binary
- **Frontend:** Inertia + React + TypeScript + Tailwind, PWA
- **Database:** PostgreSQL
- **Offline:** read-only. Shopping lists and notes stay viewable during short outages (service worker cache)

Infrastructure (VPS, DNS, reverse proxy, backups) lives in a separate repo.

## Prerequisites

- Rust ≥ 1.99 via [rustup](https://rustup.rs) (not Homebrew `rust`)
- Laravel CLI: `curl -fsSL https://laravel.com/install.sh | sh` (`laravel --version` must print "Laravel CLI")
- Node.js ≥ 24
- Docker (local Postgres via `compose.yaml`)

`make check` verifies these.

## Quick start

```bash
cp .env.example .env   # then: laravel key:generate (if not done by `laravel new`)
make check             # tools present?
make migrate           # starts Postgres, runs migrations
make dev               # Postgres + app server, queue worker, Vite → http://127.0.0.1:8000
```

The default `DATABASE_URL` in `.env.example` matches the compose Postgres:

```
DATABASE_URL=postgres://huis:huis@127.0.0.1:5432/huis
```

`make help` lists all commands (`db/up`, `db/down`, `db/psql`, `db/reset`, …).

## Households and users

Everything (lists, notes, expenses) belongs to a household, at `/<household>/...`.
A user can be in several households. There is no sign-up page; households and users are created on the command line:

```bash
laravel household:create "Sunny House"                    # slug sunny-house, or --slug ...
laravel user:create --household sunny-house [--owner]      # asks for name, email and password
laravel household:add-user sunny-house someone@example.com [--owner]
```

On the server, run the same commands in the app container:

```bash
cd /srv/huis && docker compose exec app /app/huis-app user:create --household sunny-house
```

For local development, `laravel db:seed` adds a test user: `test@example.com` / `password` (add it to a household with `household:add-user`).

## Development

See [AGENTS.md](AGENTS.md) for project layout, commands and conventions. Framework docs for the installed version ship with the `laravel-rust` crate (see `.agents/skills/`).

## Credits

App icon: [Lucide](https://lucide.dev) `house-heart` (ISC license).

## License

MIT, see [LICENSE.md](LICENSE.md).
