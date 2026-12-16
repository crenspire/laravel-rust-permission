//! The `HasRoles` trait, which gives any model roles and permissions.

use std::future::Future;

use laravel::db::{self, col};
use laravel::model::Model;

use crate::config::PermissionConfig;
use crate::error::Kind;
use crate::models::Role;
use crate::names::{IntoNames, unique};
use crate::support::{atomically, ids_named, ids_of, subject};
use crate::tables::{MODEL_HAS_PERMISSIONS, MODEL_HAS_ROLES, PERMISSIONS, ROLE_HAS_PERMISSIONS, ROLES};
use crate::wildcard::matches;

/// Roles and permissions for any model, usually your `User`.
///
/// The trait is implemented for every [`Model`], so importing it is all a model needs. Rows are
/// keyed by the model's morph name and key, so teams, API clients, or any other model can hold
/// roles too:
///
/// ```no_run
/// use crenspire_permission::HasRoles;
/// # use laravel::model::model;
/// # #[model] pub struct User { pub id: i64 }
///
/// # async fn example(user: User) -> laravel::Result<()> {
/// user.assign_role(["editor"]).await?;
/// user.give_permission_to("reports.view").await?;
///
/// if user.has_permission_to("posts.update").await? {
///     // ...
/// }
/// # Ok(()) }
/// ```
///
/// Permission checks count the model's direct permissions and the permissions of its roles. With
/// wildcards on, a granted `posts.*` covers `posts.update`, and a holder of the super admin role
/// passes every permission check. Role checks compare names exactly.
///
/// Every method queries the database: nothing is cached between calls.
pub trait HasRoles: Model {
    /// Gives the model the roles named `roles`. Roles the model already holds are left as they
    /// are.
    ///
    /// # Errors
    ///
    /// Fails with a [`NotFound`](crate::NotFound) error when any of the roles doesn't exist, and
    /// when a query fails.
    fn assign_role(&self, roles: impl IntoNames) -> impl Future<Output = laravel::Result<()>> + Send {
        let roles = roles.into_names();

        async move {
            let subject = subject(self)?;
            let ids = ids_of(Kind::Role, roles).await?;

            subject.attach(MODEL_HAS_ROLES, "role_id", &ids).await
        }
    }

    /// Takes the roles named `roles` away from the model. Names it doesn't hold are ignored.
    ///
    /// # Errors
    ///
    /// Fails when the query fails.
    fn remove_role(&self, roles: impl IntoNames) -> impl Future<Output = laravel::Result<()>> + Send {
        let roles = roles.into_names();

        async move {
            let subject = subject(self)?;
            db::table(MODEL_HAS_ROLES)
                .filter(col("model_type").eq(subject.morph))
                .filter(col("model_id").eq(subject.key.clone()))
                .filter(col("role_id").is_in(ids_named(Kind::Role, &roles)))
                .delete()
                .await?;

            Ok(())
        }
    }

    /// Makes `roles` the only roles the model holds. Syncing an empty list takes every role away
    /// from the model.
    ///
    /// # Errors
    ///
    /// Fails with a [`NotFound`](crate::NotFound) error when any of the roles doesn't exist, and
    /// when a query fails, after rolling back the others.
    fn sync_roles(&self, roles: impl IntoNames) -> impl Future<Output = laravel::Result<()>> + Send {
        let roles = roles.into_names();

        async move {
            let subject = subject(self)?;
            let ids = ids_of(Kind::Role, roles).await?;

            atomically(Box::pin(async {
                db::table(MODEL_HAS_ROLES)
                    .filter(col("model_type").eq(subject.morph))
                    .filter(col("model_id").eq(subject.key.clone()))
                    .delete()
                    .await?;

                subject.attach(MODEL_HAS_ROLES, "role_id", &ids).await
            }))
            .await
        }
    }

    /// Gives the model the permissions named `permissions` directly, whatever roles it holds.
    ///
    /// # Errors
    ///
    /// Fails with a [`NotFound`](crate::NotFound) error when any of the permissions doesn't
    /// exist, and when a query fails.
    fn give_permission_to(&self, permissions: impl IntoNames) -> impl Future<Output = laravel::Result<()>> + Send {
        let permissions = permissions.into_names();

        async move {
            let subject = subject(self)?;
            let ids = ids_of(Kind::Permission, permissions).await?;

            subject.attach(MODEL_HAS_PERMISSIONS, "permission_id", &ids).await
        }
    }

    /// Takes away permissions that the model was given directly. Its roles don't change, so the
    /// model keeps any of the permissions its roles grant.
    ///
    /// # Errors
    ///
    /// Fails when the query fails.
    fn revoke_permission_to(&self, permissions: impl IntoNames) -> impl Future<Output = laravel::Result<()>> + Send {
        let permissions = permissions.into_names();

        async move {
            let subject = subject(self)?;
            db::table(MODEL_HAS_PERMISSIONS)
                .filter(col("model_type").eq(subject.morph))
                .filter(col("model_id").eq(subject.key.clone()))
                .filter(col("permission_id").is_in(ids_named(Kind::Permission, &permissions)))
                .delete()
                .await?;

            Ok(())
        }
    }

    /// Makes `permissions` the only permissions the model is given directly.
    ///
    /// # Errors
    ///
    /// Fails with a [`NotFound`](crate::NotFound) error when any of the permissions doesn't
    /// exist, and when a query fails, after rolling back the others.
    fn sync_permissions(&self, permissions: impl IntoNames) -> impl Future<Output = laravel::Result<()>> + Send {
        let permissions = permissions.into_names();

        async move {
            let subject = subject(self)?;
            let ids = ids_of(Kind::Permission, permissions).await?;

            atomically(Box::pin(async {
                db::table(MODEL_HAS_PERMISSIONS)
                    .filter(col("model_type").eq(subject.morph))
                    .filter(col("model_id").eq(subject.key.clone()))
                    .delete()
                    .await?;

                subject.attach(MODEL_HAS_PERMISSIONS, "permission_id", &ids).await
            }))
            .await
        }
    }

    /// Takes every role and direct permission away from the model.
    ///
    /// The pivot tables can't hold a foreign key to every model type, so call this when you
    /// delete a model that holds roles, for example from the model's `deleting` hook.
    ///
    /// # Errors
    ///
    /// Fails when a query fails, after rolling back the others.
    fn forget_roles_and_permissions(&self) -> impl Future<Output = laravel::Result<()>> + Send {
        async move {
            let subject = subject(self)?;

            atomically(Box::pin(async {
                for table in [MODEL_HAS_ROLES, MODEL_HAS_PERMISSIONS] {
                    db::table(table)
                        .filter(col("model_type").eq(subject.morph))
                        .filter(col("model_id").eq(subject.key.clone()))
                        .delete()
                        .await?;
                }

                Ok(())
            }))
            .await
        }
    }

    /// Returns the roles the model holds, ordered by name.
    ///
    /// # Errors
    ///
    /// Fails when the query fails.
    fn roles(&self) -> impl Future<Output = laravel::Result<Vec<Role>>> + Send {
        async move {
            let subject = subject(self)?;
            let held = subject.rows(MODEL_HAS_ROLES).select(["model_has_roles.role_id"]);

            Role::query()
                .filter(Role::id.is_in(held))
                .order_by(Role::name)
                .get()
                .await
        }
    }

    /// Returns the names of the roles the model holds, ordered by name.
    ///
    /// # Errors
    ///
    /// Fails when the query fails.
    fn role_names(&self) -> impl Future<Output = laravel::Result<Vec<String>>> + Send {
        async move {
            let subject = subject(self)?;
            let names = subject
                .rows(MODEL_HAS_ROLES)
                .join(ROLES, col("roles.id").eq(col("model_has_roles.role_id")))
                .pluck::<String>("roles.name")
                .await?;

            Ok(unique(names))
        }
    }

    /// Returns the names of the permissions the model was given directly, ordered by name.
    ///
    /// # Errors
    ///
    /// Fails when the query fails.
    fn direct_permission_names(&self) -> impl Future<Output = laravel::Result<Vec<String>>> + Send {
        async move {
            let subject = subject(self)?;
            let names = subject
                .rows(MODEL_HAS_PERMISSIONS)
                .join(
                    PERMISSIONS,
                    col("permissions.id").eq(col("model_has_permissions.permission_id")),
                )
                .pluck::<String>("permissions.name")
                .await?;

            Ok(unique(names))
        }
    }

    /// Returns the names of every permission the model holds, directly or through its roles,
    /// ordered by name. Wildcard permissions such as `posts.*` appear as granted, not expanded.
    ///
    /// # Errors
    ///
    /// Fails when a query fails.
    fn permission_names(&self) -> impl Future<Output = laravel::Result<Vec<String>>> + Send {
        async move {
            let subject = subject(self)?;
            let mut names = self.direct_permission_names().await?;
            let through_roles = subject
                .rows(MODEL_HAS_ROLES)
                .join(
                    ROLE_HAS_PERMISSIONS,
                    col("role_has_permissions.role_id").eq(col("model_has_roles.role_id")),
                )
                .join(
                    PERMISSIONS,
                    col("permissions.id").eq(col("role_has_permissions.permission_id")),
                )
                .pluck::<String>("permissions.name")
                .await?;
            names.extend(through_roles);

            Ok(unique(names))
        }
    }

    /// Returns whether the model holds the role named `role`.
    ///
    /// # Errors
    ///
    /// Fails when the query fails.
    fn has_role(&self, role: &str) -> impl Future<Output = laravel::Result<bool>> + Send {
        self.has_any_role(role)
    }

    /// Returns whether the model holds at least one of `roles`.
    ///
    /// # Errors
    ///
    /// Fails when the query fails.
    fn has_any_role(&self, roles: impl IntoNames) -> impl Future<Output = laravel::Result<bool>> + Send {
        let roles = roles.into_names();

        async move {
            let held = self.role_names().await?;

            Ok(roles.iter().any(|role| held.contains(role)))
        }
    }

    /// Returns whether the model holds every one of `roles`.
    ///
    /// # Errors
    ///
    /// Fails when the query fails.
    fn has_all_roles(&self, roles: impl IntoNames) -> impl Future<Output = laravel::Result<bool>> + Send {
        let roles = roles.into_names();

        async move {
            let held = self.role_names().await?;

            Ok(roles.iter().all(|role| held.contains(role)))
        }
    }

    /// Returns whether the model holds `permission`, directly or through a role. With wildcards
    /// on, a granted `posts.*` or `*` also matches, and a holder of the super admin role passes
    /// every check.
    ///
    /// # Errors
    ///
    /// Fails when a query fails.
    fn has_permission_to(&self, permission: &str) -> impl Future<Output = laravel::Result<bool>> + Send {
        self.has_any_permission(permission)
    }

    /// Returns whether the model holds at least one of `permissions`.
    ///
    /// # Errors
    ///
    /// Fails when a query fails.
    fn has_any_permission(&self, permissions: impl IntoNames) -> impl Future<Output = laravel::Result<bool>> + Send {
        let permissions = permissions.into_names();

        async move {
            let grants = Grants::of(self).await?;

            Ok(permissions.iter().any(|permission| grants.allow(permission)))
        }
    }

    /// Returns whether the model holds every one of `permissions`.
    ///
    /// # Errors
    ///
    /// Fails when a query fails.
    fn has_all_permissions(&self, permissions: impl IntoNames) -> impl Future<Output = laravel::Result<bool>> + Send {
        let permissions = permissions.into_names();

        async move {
            let grants = Grants::of(self).await?;

            Ok(permissions.iter().all(|permission| grants.allow(permission)))
        }
    }

    /// Returns whether the model was given exactly `permission` directly. Roles, wildcards, and
    /// the super admin role don't count.
    ///
    /// # Errors
    ///
    /// Fails when the query fails.
    fn has_direct_permission(&self, permission: &str) -> impl Future<Output = laravel::Result<bool>> + Send {
        let permission = permission.to_owned();

        async move { Ok(self.direct_permission_names().await?.contains(&permission)) }
    }
}

impl<M: Model> HasRoles for M {}

/// What a model may do: its permissions, and whether it's a super admin.
struct Grants {
    super_admin: bool,
    wildcards: bool,
    permissions: Vec<String>,
}

impl Grants {
    async fn of<M: Model>(model: &M) -> laravel::Result<Self> {
        let config = PermissionConfig::current();

        if let Some(role) = config.super_admin_role()
            && model.has_role(role).await?
        {
            return Ok(Self {
                super_admin: true,
                wildcards: config.wildcards,
                permissions: Vec::new(),
            });
        }

        Ok(Self {
            super_admin: false,
            wildcards: config.wildcards,
            permissions: model.permission_names().await?,
        })
    }

    fn allow(&self, permission: &str) -> bool {
        if self.super_admin {
            return true;
        }
        if !self.wildcards {
            return self.permissions.iter().any(|granted| granted == permission);
        }

        self.permissions.iter().any(|granted| matches(granted, permission))
    }
}
