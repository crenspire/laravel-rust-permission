//! The test application: a `User` model, the users table, and routes behind the package's
//! middleware.

#![allow(dead_code, reason = "each test crate uses a part of the helpers")]

use crenspire_permission::{PermissionServiceProvider, RequirePermission, RequireRole};
use laravel::auth::{Authenticatable, RememberToken};
use laravel::foundation::ApplicationBuilder;
use laravel::hash::PasswordHash;
use laravel::model::{self, create, model};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

laravel::db::migrations!(pub fn migrations = "tests/migrations");

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

async fn ok() -> &'static str {
    "ok"
}

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("DB_CONNECTION", "sqlite"), ("DATABASE_URL", "sqlite::memory:")])
        .with_providers(|providers| {
            providers.add(PermissionServiceProvider);
        })
        .with_migrations(migrations())
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/admin", ok).middleware(RequireRole::<User>::new("admin"));
                route
                    .get("/reports", ok)
                    .middleware(RequirePermission::<User>::new(["reports.view", "reports.*"]));
            });
        })
        .refresh_database()
}

pub fn create() -> Application {
    configure().create()
}

/// Creates a user named `name`.
pub async fn user(name: &str) -> laravel::Result<User> {
    create!(User {
        name,
        email: format!("{}@example.com", name.to_lowercase()),
        password: "password",
    })
    .await
}
