//! The package's errors.

use std::fmt;

use laravel::errors::Status;

/// What a [`NotFound`] error couldn't find.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    /// A role.
    Role,
    /// A permission.
    Permission,
}

impl Kind {
    /// The table that stores this kind of name.
    pub(crate) const fn table(self) -> &'static str {
        match self {
            Self::Role => crate::tables::ROLES,
            Self::Permission => crate::tables::PERMISSIONS,
        }
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Role => "role",
            Self::Permission => "permission",
        })
    }
}

/// A role or permission name that doesn't exist.
///
/// Giving a model, or a role, a role or permission that hasn't been created fails with this error.
/// It renders as a `404` when a handler returns it. To check for it, downcast the
/// `laravel::Error`:
///
/// ```no_run
/// use crenspire_permission::{HasRoles, Kind, NotFound};
/// # use laravel::model::model;
/// # #[model] pub struct User { pub id: i64 }
///
/// # async fn example(user: User) {
/// if let Err(error) = user.assign_role("ghost").await {
///     if let Some(missing) = error.downcast_ref::<NotFound>() {
///         assert_eq!(missing.kind, Kind::Role);
///     }
/// }
/// # }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Status)]
#[error("There is no {kind} named {}.", quoted(.names))]
#[status(404)]
pub struct NotFound {
    /// Whether the names are roles or permissions.
    pub kind: Kind,
    /// The names that don't exist.
    pub names: Vec<String>,
}

impl NotFound {
    /// Returns the error for the `kind` names `names`.
    #[must_use]
    pub fn new(kind: Kind, names: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            kind,
            names: names.into_iter().map(Into::into).collect(),
        }
    }
}

fn quoted(names: &[String]) -> String {
    names
        .iter()
        .map(|name| format!("`{name}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_message_lists_every_missing_name() {
        let error = NotFound::new(Kind::Permission, ["posts.create", "posts.update"]);

        assert_eq!(
            error.to_string(),
            "There is no permission named `posts.create`, `posts.update`."
        );
    }
}
