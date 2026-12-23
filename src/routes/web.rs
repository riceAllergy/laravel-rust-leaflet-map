use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use laravel::rate_limit::Limit;

use crate::http::handlers::{assets, auth, home};

pub fn routes(route: &mut Router) {
    route.get("/", home::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login).middleware(Throttle::new(Limit::per_minute(5)).bucket("login"));
        route.get("/register", auth::show_register);
        route.post("/register", auth::register).middleware(Throttle::new(Limit::per_minute(3)).bucket("register"));
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", auth::logout);
        route.get("/account", auth::current_user);
        route.get("/assets", assets::index);
        route.get("/assets/create", assets::create_page);
        route.post("/assets", assets::store);
        route.get("/assets.geojson", assets::geojson);
        route.get("/assets/{id}/edit", assets::edit);
        route.get("/assets/{id}", assets::show);
        route.put("/assets/{id}", assets::update);
        route.delete("/assets/{id}", assets::destroy);
        route.post("/geojson/analyze", assets::analyze);
    });

    route.fallback(async || laravel::abort(404));
}
