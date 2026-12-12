use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, content_security_policy};
use crate::models::User;
use crate::routes;

/// The health check: the deploy script (huis-deploy in infra) waits for it.
/// Not in the route table, so the reserved-slugs test reads it from here.
pub const HEALTH_CHECK: &str = "/up";

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).health(HEALTH_CHECK);
        })
        .with_middleware(|middleware, _| {
            // In production, Caddy terminates HTTPS and forwards requests over the
            // Docker network. Trust X-Forwarded-* only from private networks, so the
            // real client IP (rate limiting) and https:// URLs work, while clients
            // on the internet can't spoof those headers.
            middleware.trust_proxies(["10.0.0.0/8", "172.16.0.0/12", "192.168.0.0/16"]);

            middleware.web(|web| {
                web.append(content_security_policy);
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
