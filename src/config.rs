//! The package's settings, read from `PERMISSION_*` environment variables.

use std::fmt;
use std::str::FromStr;

use laravel::config::Section;

/// The column type that stores your models' keys in the `model_id` columns of the
/// `model_has_roles` and `model_has_permissions` tables.
///
/// Pick the one that matches the primary key of the models that hold roles. `PERMISSION_KEY_TYPE`
/// sets it to `int`, `uuid`, or `string`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum KeyType {
    /// A big integer column, for `i64`, `u64`, and the other integer keys.
    #[default]
    Int,
    /// A UUID column, for `Uuid` keys.
    Uuid,
    /// A string column, for `Ulid` and `String` keys.
    String,
}

impl KeyType {
    /// Returns the name that `PERMISSION_KEY_TYPE` uses for this key type.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Int => "int",
            Self::Uuid => "uuid",
            Self::String => "string",
        }
    }
}

impl fmt::Display for KeyType {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for KeyType {
    type Err = InvalidKeyType;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "int" => Ok(Self::Int),
            "uuid" => Ok(Self::Uuid),
            "string" => Ok(Self::String),
            _ => Err(InvalidKeyType(value.to_owned())),
        }
    }
}

/// The error for a `PERMISSION_KEY_TYPE` that isn't `int`, `uuid`, or `string`.
///
/// The application doesn't start with such a value, and its startup error names the variable.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` isn't a key type: use `int`, `uuid`, or `string`, the type of your models' keys")]
pub struct InvalidKeyType(pub String);

/// The package's configuration section.
///
/// Every field reads an environment variable. An application may change the settings in code from
/// `with_config`, which runs after the package's provider:
///
/// ```no_run
/// use crenspire_permission::PermissionConfig;
/// use laravel::Application;
///
/// Application::configure().with_config(|config, _| {
///     config.section_mut::<PermissionConfig>().super_admin_role = Some("super-admin".into());
/// });
/// ```
#[derive(Debug, Clone, Section)]
pub struct PermissionConfig {
    /// The column type of `model_id` in the pivot tables. Changing it after the migrations have
    /// run needs a migration of your own.
    #[env("PERMISSION_KEY_TYPE", default = KeyType::Int)]
    pub key_type: KeyType,

    /// Whether a granted permission such as `posts.*` or `*` covers more specific permissions
    /// such as `posts.update`.
    #[env("PERMISSION_WILDCARDS", default = true)]
    pub wildcards: bool,

    /// A role whose holders pass every permission check, such as `super-admin`. No role is a super
    /// admin unless it's set.
    #[env("PERMISSION_SUPER_ADMIN_ROLE")]
    pub super_admin_role: Option<String>,
}

impl PermissionConfig {
    /// Returns the super admin role's name, or `None` when it isn't set or is blank.
    #[must_use]
    pub fn super_admin_role(&self) -> Option<&str> {
        self.super_admin_role
            .as_deref()
            .map(str::trim)
            .filter(|role| !role.is_empty())
    }

    /// Returns the running application's settings.
    ///
    /// # Panics
    ///
    /// Panics outside an application context, as `laravel::config()` does.
    pub(crate) fn current() -> Self {
        laravel::config().section::<Self>().clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_types_parse_case_insensitively() {
        assert_eq!("int".parse::<KeyType>(), Ok(KeyType::Int));
        assert_eq!(" UUID ".parse::<KeyType>(), Ok(KeyType::Uuid));
        assert_eq!("String".parse::<KeyType>(), Ok(KeyType::String));
        assert_eq!("bigint".parse::<KeyType>(), Err(InvalidKeyType("bigint".to_owned())));
    }
}
