use laravel::http::{Next, Request, Response, middleware};
use laravel::view;

/// A strict Content-Security-Policy: scripts and styles run only with this request's
/// nonce, which `vite(...)`, the inline theme script in app.html and Inertia (through
/// the `csp-nonce` meta tag) put on their tags. Scripts those load are trusted in turn
/// (`strict-dynamic`). The second line of defence if user content (notes, later more)
/// ever slips past the escaping.
///
/// Not sent in local development: Vite's dev server injects styles and talks to its
/// own origin over a websocket. The nonce is set anyway, so the templates are the same.
#[middleware]
pub async fn content_security_policy(request: Request, next: Next) -> Response {
    let nonce = laravel::str::random(32);
    view::use_csp_nonce(&nonce);

    let response = next.run(request).await;

    if laravel::config().app.env.is_local() {
        return response;
    }

    response.with_header("content-security-policy", policy(&nonce))
}

fn policy(nonce: &str) -> String {
    [
        "default-src 'self'".to_string(),
        format!("script-src 'nonce-{nonce}' 'strict-dynamic'"),
        format!("style-src 'self' 'nonce-{nonce}'"),
        // The service worker (public/sw.js).
        "worker-src 'self'".to_string(),
        "object-src 'none'".to_string(),
        "base-uri 'none'".to_string(),
        "form-action 'self'".to_string(),
        "frame-ancestors 'none'".to_string(),
    ]
    .join("; ")
}
