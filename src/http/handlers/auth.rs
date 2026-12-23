use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::Valid;

use crate::models::User;

#[laravel::form]
#[validate(anyone)]
pub struct Login {
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
    #[serde(default)]
    pub remember: bool,
}

#[laravel::form]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length = 255)]
    pub name: String,
    #[validate(required, email, max_length = 255)]
    pub email: String,
    #[validate(required, min_length = 12, confirmed)]
    pub password: Password,
}

#[laravel::auth::page(login)]
pub async fn show_login() -> laravel::Result<inertia::Response> {
    inertia::render("Auth/Login", props! {})
}

pub async fn show_register() -> laravel::Result<inertia::Response> {
    inertia::render("Auth/Register", props! {})
}

pub async fn login(auth: Auth<User>, Valid(form): Valid<Login>) -> laravel::Result<Redirect> {
    auth.attempt(&form.email, &form.password).remember(form.remember).await?;
    Ok(Redirect::to("/assets"))
}

pub async fn register(auth: Auth<User>, Valid(form): Valid<Register>) -> laravel::Result<Redirect> {
    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
    })
    .await?;

    auth.login(&user).await?;
    Ok(Redirect::to("/assets"))
}

pub async fn logout(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();
    Ok(Redirect::to("/login"))
}

pub async fn current_user(Authenticated(user): Authenticated<User>) -> laravel::Result<inertia::Response> {
    inertia::render("Auth/Account", props! { user })
}
