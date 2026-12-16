//! Abilities for Laravel's authorization: pass these where a policy method goes.
//!
//! Each function here has the shape of an async policy method, so `can` and `authorize` take it
//! as they take your own policies' methods, on a user, on `Auth`, or on the `Request`:
//!
//! ```no_run
//! use crenspire_permission::abilities;
//! use laravel::prelude::*;
//! # use laravel::auth::{Authenticatable, RememberToken};
//! # use laravel::hash::PasswordHash;
//! # use laravel::model::model;
//! # #[model] #[derive(Authenticatable)] pub struct User { pub id: i64, pub email: String, #[serde(skip)] pub password: PasswordHash, #[serde(skip)] pub remember_token: Option<RememberToken> }
//!
//! pub async fn update(user: Authenticated<User>) -> laravel::Result<&'static str> {
//!     user.authorize(abilities::can, "posts.update").await?;
//!
//!     Ok("Updated")
//! }
//! ```
//!
//! A denied check responds with a `403`, as a policy that returns `false` does. To let a
//! permission override one of your own policies, check it inside the policy method:
//!
//! ```no_run
//! use crenspire_permission::HasRoles;
//! use laravel::auth::policy;
//! # use laravel::model::model;
//! # #[model] pub struct User { pub id: i64 }
//! # #[model] pub struct Post { pub id: i64, pub user_id: i64 }
//!
//! pub struct PostPolicy;
//!
//! #[policy]
//! impl PostPolicy {
//!     pub async fn update(user: &User, post: &Post) -> laravel::Result<bool> {
//!         Ok(user.id == post.user_id || user.has_permission_to("posts.update-any").await?)
//!     }
//! }
//! ```

use laravel::model::Model;

use crate::has_roles::HasRoles;

/// Allows users who hold `permission`, directly or through a role, with wildcards and the super
/// admin role applied: `user.authorize(abilities::can, "reports.view")`.
///
/// # Errors
///
/// Fails when a query fails.
pub async fn can<U: Model>(user: &U, permission: &str) -> laravel::Result<bool> {
    user.has_permission_to(permission).await
}

/// Allows users who hold at least one of `permissions`:
/// `user.authorize(abilities::can_any, &["posts.update", "posts.delete"])`.
///
/// # Errors
///
/// Fails when a query fails.
pub async fn can_any<U: Model>(user: &U, permissions: &[&str]) -> laravel::Result<bool> {
    user.has_any_permission(permissions).await
}

/// Allows users who hold the role named `role`.
///
/// # Errors
///
/// Fails when the query fails.
pub async fn is_role<U: Model>(user: &U, role: &str) -> laravel::Result<bool> {
    user.has_role(role).await
}

/// Allows users who hold at least one of `roles`:
/// `user.authorize(abilities::is_any_role, &["admin", "editor"])`.
///
/// # Errors
///
/// Fails when the query fails.
pub async fn is_any_role<U: Model>(user: &U, roles: &[&str]) -> laravel::Result<bool> {
    user.has_any_role(roles).await
}
