//! The package's table names, shared with the Go package so both can use one database.

/// The `roles` table.
pub(crate) const ROLES: &str = "roles";
/// The `permissions` table.
pub(crate) const PERMISSIONS: &str = "permissions";
/// The permissions each role grants.
pub(crate) const ROLE_HAS_PERMISSIONS: &str = "role_has_permissions";
/// The roles each model holds.
pub(crate) const MODEL_HAS_ROLES: &str = "model_has_roles";
/// The permissions each model was given directly.
pub(crate) const MODEL_HAS_PERMISSIONS: &str = "model_has_permissions";
