use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;
use laravel::routing::{Action, resource};

use crate::http::handlers::{post_likes, posts, registrations, sessions, users};
use crate::http::middleware::ensure_admin;

pub fn routes(route: &mut Router) {
    route.get("/", posts::index);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
        route.get("/register", registrations::create);
        route.post("/register", registrations::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);

        resource!(posts)
            .except([Action::Index])
            .without_middleware_for::<Authenticate>([Action::Show]);

        route.post("/posts/{post}/like", post_likes::store);
        route.delete("/posts/{post}/like", post_likes::destroy);

        route.middleware(ensure_admin).group(|route| {
            resource!(users::{index, store, update, destroy});
        });
    });

    resource!(users::{show});

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
