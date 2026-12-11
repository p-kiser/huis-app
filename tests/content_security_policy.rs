use laravel::testing::prelude::*;

/// The nonce in the page's Content-Security-Policy header.
fn nonce_of(policy: &str) -> &str {
    policy
        .split("'nonce-")
        .nth(1)
        .and_then(|rest| rest.split('\'').next())
        .expect("the policy allows a nonce")
}

#[laravel::test]
async fn pages_allow_only_their_own_scripts(app: Application) {
    let response = app.get("/login").await;
    response
        .assert_ok()
        .assert_header_contains("content-security-policy", "'strict-dynamic'")
        .assert_header_contains("content-security-policy", "object-src 'none'")
        .assert_header_contains("content-security-policy", "frame-ancestors 'none'");

    let policy = response.header("content-security-policy").expect("sent");
    let nonce = nonce_of(policy);

    // Every script that runs (Vite's and the inline theme script) and the meta tag that
    // Vite and Inertia read it from carry the same nonce. Inertia's page data is a JSON
    // block the browser doesn't run, so it needs none.
    let html = response.text();
    let nonce = format!("nonce=\"{nonce}\"");
    let scripts = html
        .split('<')
        .filter(|tag| tag.starts_with("script") && !tag.contains("type=\"application/json\""));
    for tag in scripts {
        assert!(tag.contains(&nonce), "<{tag}");
    }
    assert!(
        html.contains(&format!("<meta property=\"csp-nonce\" {nonce}>")),
        "{html}"
    );
}

#[laravel::test]
async fn every_response_gets_a_new_nonce(app: Application) {
    let first = app.get("/login").await;
    let second = app.get("/login").await;

    assert_ne!(
        nonce_of(first.header("content-security-policy").expect("sent")),
        nonce_of(second.header("content-security-policy").expect("sent")),
    );
}
