//! Query scopes that find the models holding roles or permissions.
//!
//! Each function returns a scope for a model query's `scope` method:
//!
//! ```no_run
//! use crenspire_permission::{with_permission, with_role, without_role};
//! # use laravel::model::model;
//! # #[model] pub struct User { pub id: i64 }
//!
//! # async fn example() -> laravel::Result<()> {
//! let editors = User::query().scope(with_role("editor")).get().await?;
//! let others = User::query().scope(without_role("editor")).get().await?;
//! let viewers = User::query().scope(with_permission("reports.view")).get().await?;
//! # Ok(()) }
//! ```
//!
//! The scopes match on the model's key and compare names exactly: they don't apply wildcards or
//! the super admin role.

use laravel::db::{self, Builder, Condition, col};
use laravel::model::Model;

use crate::names::IntoNames;
use crate::tables::{MODEL_HAS_PERMISSIONS, MODEL_HAS_ROLES, PERMISSIONS, ROLE_HAS_PERMISSIONS, ROLES};

/// A scope that keeps the models holding at least one of `roles`.
pub fn with_role<M: Model>(roles: impl IntoNames) -> impl FnOnce(Builder<M>) -> Builder<M> {
    let roles = roles.into_names();

    move |query| query.filter(M::META.key.is_in(holders_of_roles(M::META.morph, &roles)))
}

/// A scope that keeps the models holding none of `roles`.
pub fn without_role<M: Model>(roles: impl IntoNames) -> impl FnOnce(Builder<M>) -> Builder<M> {
    let roles = roles.into_names();

    move |query| query.filter(M::META.key.is_not_in(holders_of_roles(M::META.morph, &roles)))
}

/// A scope that keeps the models holding at least one of `permissions`, directly or through a
/// role.
pub fn with_permission<M: Model>(permissions: impl IntoNames) -> impl FnOnce(Builder<M>) -> Builder<M> {
    let permissions = permissions.into_names();

    move |query| query.filter(holders_of_permissions::<M>(&permissions))
}

/// A scope that keeps the models holding none of `permissions`, directly or through a role.
pub fn without_permission<M: Model>(permissions: impl IntoNames) -> impl FnOnce(Builder<M>) -> Builder<M> {
    let permissions = permissions.into_names();

    move |query| query.filter(!holders_of_permissions::<M>(&permissions))
}

/// Selects the key of each model of type `morph` that holds one of `roles`.
fn holders_of_roles(morph: &'static str, roles: &[String]) -> Builder {
    db::table(MODEL_HAS_ROLES)
        .join(ROLES, col("roles.id").eq(col("model_has_roles.role_id")))
        .filter(col("model_has_roles.model_type").eq(morph))
        .filter(col("roles.name").is_in(roles))
        .select(["model_has_roles.model_id"])
}

/// Matches the models of type `M` that hold one of `permissions`, directly or through a role.
fn holders_of_permissions<M: Model>(permissions: &[String]) -> Condition {
    let morph = M::META.morph;
    let direct = db::table(MODEL_HAS_PERMISSIONS)
        .join(
            PERMISSIONS,
            col("permissions.id").eq(col("model_has_permissions.permission_id")),
        )
        .filter(col("model_has_permissions.model_type").eq(morph))
        .filter(col("permissions.name").is_in(permissions))
        .select(["model_has_permissions.model_id"]);
    let through_roles = db::table(MODEL_HAS_ROLES)
        .join(
            ROLE_HAS_PERMISSIONS,
            col("role_has_permissions.role_id").eq(col("model_has_roles.role_id")),
        )
        .join(
            PERMISSIONS,
            col("permissions.id").eq(col("role_has_permissions.permission_id")),
        )
        .filter(col("model_has_roles.model_type").eq(morph))
        .filter(col("permissions.name").is_in(permissions))
        .select(["model_has_roles.model_id"]);

    M::META.key.is_in(direct) | M::META.key.is_in(through_roles)
}
