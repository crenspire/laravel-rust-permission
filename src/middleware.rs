//! Route middleware that require roles or permissions.

use std::fmt;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::auth::Authenticatable;
use laravel::http::{Middleware, Next, Request, Response};
use laravel::model::Model;

use crate::has_roles::HasRoles;
use crate::names::IntoNames;

/// The message of the `403` that the middleware respond with.
const FORBIDDEN: &str = "This action is unauthorized.";

/// Middleware that lets through only logged-in users of type `U` who hold at least one of the
/// roles it names. Guests get a `401` and other users a `403`:
///
/// ```no_run
/// use crenspire_permission::RequireRole;
/// # use laravel::auth::{Authenticatable, RememberToken};
/// # use laravel::hash::PasswordHash;
/// # use laravel::model::model;
/// # use laravel::routing::Router;
/// # #[model] #[derive(Authenticatable)] pub struct User { pub id: i64, pub email: String, #[serde(skip)] pub password: PasswordHash, #[serde(skip)] pub remember_token: Option<RememberToken> }
/// # async fn dashboard() {}
///
/// # fn routes(route: &mut Router) {
/// route.middleware(RequireRole::<User>::new(["admin", "editor"])).group(|route| {
///     route.get("/admin", dashboard);
/// });
/// # }
/// ```
///
/// The middleware reads the logged-in user, so it must run after the session starts, as route
/// and `web` group middleware do. To send guests to the login page rather than give them a `401`,
/// put [`Authenticate`](laravel::auth::Authenticate) before it.
pub struct RequireRole<U> {
    roles: Arc<[String]>,
    user: PhantomData<fn() -> U>,
}

impl<U> RequireRole<U> {
    /// Returns the middleware, which lets through users who hold at least one of `roles`.
    #[must_use]
    pub fn new(roles: impl IntoNames) -> Self {
        Self {
            roles: roles.into_names().into(),
            user: PhantomData,
        }
    }

    /// Returns the roles that the middleware accepts.
    #[must_use]
    pub fn roles(&self) -> &[String] {
        &self.roles
    }
}

impl<U> Clone for RequireRole<U> {
    fn clone(&self) -> Self {
        Self {
            roles: Arc::clone(&self.roles),
            user: PhantomData,
        }
    }
}

impl<U> fmt::Debug for RequireRole<U> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RequireRole")
            .field("roles", &self.roles)
            .finish()
    }
}

impl<U: Model + Authenticatable> Middleware for RequireRole<U> {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let Some(user) = request.user::<U>().await? else {
            return Err(laravel::abort(401));
        };
        if !user.has_any_role(&self.roles[..]).await? {
            return Err(laravel::abort_with(403, FORBIDDEN));
        }

        Ok(next.run(request).await)
    }
}

/// Middleware that lets through only logged-in users of type `U` who hold at least one of the
/// permissions it names, directly or through a role. Wildcards and the super admin role apply.
/// Guests get a `401` and other users a `403`:
///
/// ```no_run
/// use crenspire_permission::RequirePermission;
/// # use laravel::auth::{Authenticatable, RememberToken};
/// # use laravel::hash::PasswordHash;
/// # use laravel::model::model;
/// # use laravel::routing::Router;
/// # #[model] #[derive(Authenticatable)] pub struct User { pub id: i64, pub email: String, #[serde(skip)] pub password: PasswordHash, #[serde(skip)] pub remember_token: Option<RememberToken> }
/// # async fn index() {}
///
/// # fn routes(route: &mut Router) {
/// route.get("/reports", index).middleware(RequirePermission::<User>::new("reports.view"));
/// # }
/// ```
pub struct RequirePermission<U> {
    permissions: Arc<[String]>,
    user: PhantomData<fn() -> U>,
}

impl<U> RequirePermission<U> {
    /// Returns the middleware, which lets through users who hold at least one of `permissions`.
    #[must_use]
    pub fn new(permissions: impl IntoNames) -> Self {
        Self {
            permissions: permissions.into_names().into(),
            user: PhantomData,
        }
    }

    /// Returns the permissions that the middleware accepts.
    #[must_use]
    pub fn permissions(&self) -> &[String] {
        &self.permissions
    }
}

impl<U> Clone for RequirePermission<U> {
    fn clone(&self) -> Self {
        Self {
            permissions: Arc::clone(&self.permissions),
            user: PhantomData,
        }
    }
}

impl<U> fmt::Debug for RequirePermission<U> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RequirePermission")
            .field("permissions", &self.permissions)
            .finish()
    }
}

impl<U: Model + Authenticatable> Middleware for RequirePermission<U> {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let Some(user) = request.user::<U>().await? else {
            return Err(laravel::abort(401));
        };
        if !user.has_any_permission(&self.permissions[..]).await? {
            return Err(laravel::abort_with(403, FORBIDDEN));
        }

        Ok(next.run(request).await)
    }
}
