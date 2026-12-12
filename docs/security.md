# Security

## Accounts and sessions

- Passwords: bcrypt
- Password change logs out all other sessions and "remember me" cookies
- Login limits:
  - 5 per minute per email and IP
  - 10 per 15 minutes per account
  - reset on successful login
- Session cookie: HTTP-only, HTTPS-only, `SameSite=Lax`
- Session lifetime: 2 hours idle, unless "remember me"
- CSRF: same-origin check or CSRF token (framework)

## Tenant isolation

- Household routes: membership check (404 for non-members), scoped bindings, queries through the
  household; see [multi-tenancy](multi-tenancy.md)
- Policies within a household
- Other users serialized with ID and name only

## Browser

- Content Security Policy (`src/http/middleware/csp.rs`):
  - scripts: per-request nonce, `'strict-dynamic'`
  - `object-src 'none'`, `base-uri 'none'`, `form-action 'self'`, `frame-ancestors 'none'`
- Notes: Markdown subset, no raw HTML
- Headers (Caddy): HSTS, `nosniff`, `Referrer-Policy: strict-origin-when-cross-origin`, no `Server`
- Inertia history encryption, key rotated on logout
- Offline cache cleared when the login page is served

## Server

- App database role: rows only (no DDL); migrations run as schema owner
- Containers: non-root, read-only file system, all capabilities dropped, `no-new-privileges`
- Only Caddy exposed
- Forwarded headers trusted from the private Docker network only
- Deploy key: forced command, deploys an image tag, nothing else
- Backups: encrypted on the server, upload-only key, object lock 30 days

## Supply chain

- GitHub Actions pinned to commit hashes
- Weekly updates with Dependabot, 5-day cooldown
- Weekly image rebuild on fresh base images
