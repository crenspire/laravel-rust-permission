//! Creating and deleting roles and permissions, and granting permissions to roles.

use laravel::db::{self, col};

use crate::error::{Kind, NotFound};
use crate::models::{Permission, Role};
use crate::names::{IntoNames, unique};
use crate::support::{atomically, ids_named, ids_of};
use crate::tables::{MODEL_HAS_PERMISSIONS, MODEL_HAS_ROLES, PERMISSIONS, ROLE_HAS_PERMISSIONS, ROLES};

/// Creates the role named `name`, or returns it if it already exists, so seeders may call it
/// every time they run:
///
/// ```no_run
/// # async fn example() -> laravel::Result<()> {
/// let editor = crenspire_permission::create_role("editor").await?;
/// # Ok(()) }
/// ```
///
/// # Errors
///
/// Fails when the query fails.
pub async fn create_role(name: &str) -> laravel::Result<Role> {
    Role::first_or_create(Role::name.eq(name), Role::create().name(name.to_owned())).await
}

/// Creates the permission named `name`, or returns it if it already exists.
///
/// # Errors
///
/// Fails when the query fails.
pub async fn create_permission(name: &str) -> laravel::Result<Permission> {
    Permission::first_or_create(Permission::name.eq(name), Permission::create().name(name.to_owned())).await
}

/// Returns the role named `name`.
///
/// # Errors
///
/// Fails with a [`NotFound`] error, which renders as a `404`, when there's no such role, and when
/// the query fails.
pub async fn find_role(name: &str) -> laravel::Result<Role> {
    match Role::first_where(Role::name.eq(name)).await? {
        Some(role) => Ok(role),
        None => Err(NotFound::new(Kind::Role, [name]).into()),
    }
}

/// Returns the permission named `name`.
///
/// # Errors
///
/// Fails with a [`NotFound`] error, which renders as a `404`, when there's no such permission,
/// and when the query fails.
pub async fn find_permission(name: &str) -> laravel::Result<Permission> {
    match Permission::first_where(Permission::name.eq(name)).await? {
        Some(permission) => Ok(permission),
        None => Err(NotFound::new(Kind::Permission, [name]).into()),
    }
}

/// Returns every role, ordered by name.
///
/// # Errors
///
/// Fails when the query fails.
pub async fn all_roles() -> laravel::Result<Vec<Role>> {
    Role::query().order_by(Role::name).get().await
}

/// Returns every permission, ordered by name.
///
/// # Errors
///
/// Fails when the query fails.
pub async fn all_permissions() -> laravel::Result<Vec<Permission>> {
    Permission::query().order_by(Permission::name).get().await
}

/// Deletes the role named `name` and takes it away from every model that holds it. Deleting a
/// role that doesn't exist does nothing.
///
/// # Errors
///
/// Fails when a query fails, after rolling back the others.
pub async fn delete_role(name: &str) -> laravel::Result<()> {
    let names = vec![name.to_owned()];

    atomically(Box::pin(async move {
        let ids = ids_named(Kind::Role, &names);
        db::table(ROLE_HAS_PERMISSIONS)
            .filter(col("role_id").is_in(ids.clone()))
            .delete()
            .await?;
        db::table(MODEL_HAS_ROLES)
            .filter(col("role_id").is_in(ids))
            .delete()
            .await?;
        db::table(ROLES).filter(col("name").is_in(&names)).delete().await?;

        Ok(())
    }))
    .await
}

/// Deletes the permission named `name` and takes it away from every role and model that holds
/// it. Deleting a permission that doesn't exist does nothing.
///
/// # Errors
///
/// Fails when a query fails, after rolling back the others.
pub async fn delete_permission(name: &str) -> laravel::Result<()> {
    let names = vec![name.to_owned()];

    atomically(Box::pin(async move {
        let ids = ids_named(Kind::Permission, &names);
        db::table(ROLE_HAS_PERMISSIONS)
            .filter(col("permission_id").is_in(ids.clone()))
            .delete()
            .await?;
        db::table(MODEL_HAS_PERMISSIONS)
            .filter(col("permission_id").is_in(ids))
            .delete()
            .await?;
        db::table(PERMISSIONS)
            .filter(col("name").is_in(&names))
            .delete()
            .await?;

        Ok(())
    }))
    .await
}

/// Grants `permissions` to the role named `role`. Permissions the role already grants are left as
/// they are:
///
/// ```no_run
/// # async fn example() -> laravel::Result<()> {
/// crenspire_permission::give_permission_to_role("editor", ["posts.create", "posts.update"]).await?;
/// # Ok(()) }
/// ```
///
/// # Errors
///
/// Fails with a [`NotFound`] error when the role or any of the permissions doesn't exist, and
/// when a query fails.
pub async fn give_permission_to_role(role: &str, permissions: impl IntoNames) -> laravel::Result<()> {
    let permissions = permissions.into_names();
    let role = find_role(role).await?;
    let ids = ids_of(Kind::Permission, permissions).await?;

    grant(role.id, &ids).await
}

/// Takes `permissions` away from the role named `role`. Names the role doesn't grant are ignored.
///
/// # Errors
///
/// Fails with a [`NotFound`] error when the role doesn't exist, and when the query fails.
pub async fn revoke_permission_from_role(role: &str, permissions: impl IntoNames) -> laravel::Result<()> {
    let permissions = permissions.into_names();
    let role = find_role(role).await?;
    db::table(ROLE_HAS_PERMISSIONS)
        .filter(col("role_id").eq(role.id))
        .filter(col("permission_id").is_in(ids_named(Kind::Permission, &permissions)))
        .delete()
        .await?;

    Ok(())
}

/// Makes `permissions` the only permissions that the role named `role` grants. Syncing an empty
/// list takes every permission away from the role.
///
/// # Errors
///
/// Fails with a [`NotFound`] error when the role or any of the permissions doesn't exist, and
/// when a query fails, after rolling back the others.
pub async fn sync_role_permissions(role: &str, permissions: impl IntoNames) -> laravel::Result<()> {
    let permissions = permissions.into_names();
    let role = find_role(role).await?;
    let ids = ids_of(Kind::Permission, permissions).await?;

    atomically(Box::pin(async move {
        db::table(ROLE_HAS_PERMISSIONS)
            .filter(col("role_id").eq(role.id))
            .delete()
            .await?;

        grant(role.id, &ids).await
    }))
    .await
}

/// Returns the names of the permissions that the role named `role` grants, ordered by name. A
/// role that doesn't exist grants none.
///
/// # Errors
///
/// Fails when the query fails.
pub async fn role_permissions(role: &str) -> laravel::Result<Vec<String>> {
    let names = db::table(PERMISSIONS)
        .join(
            ROLE_HAS_PERMISSIONS,
            col("role_has_permissions.permission_id").eq(col("permissions.id")),
        )
        .join(ROLES, col("roles.id").eq(col("role_has_permissions.role_id")))
        .filter(col("roles.name").eq(role))
        .pluck::<String>("permissions.name")
        .await?;

    Ok(unique(names))
}

/// Inserts a `role_has_permissions` row for each of `permission_ids`, keeping rows that exist.
async fn grant(role_id: i64, permission_ids: &[i64]) -> laravel::Result<()> {
    if permission_ids.is_empty() {
        return Ok(());
    }

    let rows: Vec<db::Values> = permission_ids
        .iter()
        .map(|id| db::Values::new().set("permission_id", *id).set("role_id", role_id))
        .collect();
    db::table(ROLE_HAS_PERMISSIONS).insert_or_ignore(rows).await?;

    Ok(())
}
