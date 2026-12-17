//! Roles and permissions for [Laravel Rust](https://github.com/laravel/rust-framework), in the
//! spirit of `spatie/laravel-permission`.
//!
//! Roles group permissions, and any model (usually your `User`) can hold roles, permissions given
//! to it directly, or both. Register the provider in `src/app.rs`:
//!
//! ```no_run
//! use laravel::Application;
//!
//! Application::configure().with_providers(|providers| {
//!     providers.add(crenspire_permission::PermissionServiceProvider);
//! });
//! ```
//!
//! Then create roles and permissions, and give them to your models through [`HasRoles`]:
//!
//! ```no_run
//! use crenspire_permission::{HasRoles, create_permission, create_role, give_permission_to_role};
//! # use laravel::model::model;
//! # #[model] pub struct User { pub id: i64 }
//!
//! # async fn example(user: User) -> laravel::Result<()> {
//! create_permission("posts.update").await?;
//! create_role("editor").await?;
//! give_permission_to_role("editor", ["posts.update"]).await?;
//!
//! user.assign_role(["editor"]).await?;
//! assert!(user.has_permission_to("posts.update").await?);
//! # Ok(()) }
//! ```
//!
//! Check permissions with Laravel's authorization through [`abilities`], protect routes with
//! [`RequireRole`] and [`RequirePermission`], and find holders with the query [`scopes`].
//!
//! # Configuration
//!
//! [`PermissionConfig`] reads these environment variables:
//!
//! | Variable | Default | Meaning |
//! | --- | --- | --- |
//! | `PERMISSION_KEY_TYPE` | `int` | Column type that stores your models' keys: `int`, `uuid`, or `string`. Set it before the first `migrate`. |
//! | `PERMISSION_WILDCARDS` | `true` | Let `posts.*` or `*` cover more specific permissions. |
//! | `PERMISSION_SUPER_ADMIN_ROLE` | none | A role whose holders pass every permission check. |
//!
//! The package targets Laravel Rust 0.4, which is in beta, and may need changes when the framework
//! releases breaking changes.

#![warn(missing_docs)]

pub mod abilities;
mod commands;
mod config;
mod error;
mod has_roles;
mod middleware;
mod models;
mod names;
mod roles;
pub mod scopes;
mod support;
mod tables;
mod wildcard;

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

pub use self::config::{InvalidKeyType, KeyType, PermissionConfig};
pub use self::error::{Kind, NotFound};
pub use self::has_roles::HasRoles;
pub use self::middleware::{RequirePermission, RequireRole};
pub use self::models::{Permission, Role};
pub use self::names::IntoNames;
pub use self::roles::{
    all_permissions, all_roles, create_permission, create_role, delete_permission, delete_role, find_permission,
    find_role, give_permission_to_role, revoke_permission_from_role, role_permissions, sync_role_permissions,
};
pub use self::scopes::{with_permission, with_role, without_permission, without_role};
pub use self::wildcard::matches;

laravel::db::migrations!(fn migrations = "database/migrations");

/// The package's service provider. Register it in `src/app.rs` with `with_providers`.
///
/// It reads [`PermissionConfig`] from the environment, adds the migration that creates the
/// `roles`, `permissions`, `role_has_permissions`, `model_has_roles`, and `model_has_permissions`
/// tables, and adds the `permission:create-role`, `permission:create-permission`, and
/// `permission:show` commands.
#[derive(Debug, Clone, Copy, Default)]
pub struct PermissionServiceProvider;

impl ServiceProvider for PermissionServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
        app.discover(env!("CARGO_CRATE_NAME"));
    }
}
