//! The `Role` and `Permission` models.

use laravel::model::model;
use laravel::time::Timestamp;

/// A named group of permissions, such as `editor`, stored in the `roles` table.
///
/// Create roles with [`create_role`](crate::create_role) and grant them permissions with
/// [`give_permission_to_role`](crate::give_permission_to_role). `Role` is an ordinary model, so you
/// may also query it yourself:
///
/// ```no_run
/// use crenspire_permission::Role;
///
/// # async fn example() -> laravel::Result<()> {
/// let roles = Role::query().order_by(Role::name).get().await?;
/// # Ok(()) }
/// ```
#[model]
pub struct Role {
    /// The role's key.
    pub id: i64,
    /// The role's name, which is unique, such as `editor`.
    pub name: String,
    /// When the role was created.
    pub created_at: Timestamp,
    /// When the role last changed.
    pub updated_at: Timestamp,
}

/// A named ability, such as `posts.update`, stored in the `permissions` table.
///
/// Create permissions with [`create_permission`](crate::create_permission). A dotted style such as
/// `posts.update` works well with [wildcards](crate::matches).
#[model]
pub struct Permission {
    /// The permission's key.
    pub id: i64,
    /// The permission's name, which is unique, such as `posts.update`.
    pub name: String,
    /// When the permission was created.
    pub created_at: Timestamp,
    /// When the permission last changed.
    pub updated_at: Timestamp,
}
