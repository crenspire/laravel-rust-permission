# Permission

<!-- crenspire:header -->
![Laravel Rust 0.3](https://img.shields.io/badge/Laravel%20Rust-0.3-ff2d20) ![Rust 1.99+](https://img.shields.io/badge/rust-1.99%2B-dea584) [![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Also available for Laravel Go: [crenspire/laravel-go-permission](https://github.com/crenspire/laravel-go-permission).

<!-- crenspire:docs -->
**Documentation:** [crenspire.github.io/laravel-rust-permission](https://crenspire.github.io/laravel-rust-permission/)

Roles and permissions for [Laravel Rust](https://github.com/laravel/rust-framework), in the spirit of `spatie/laravel-permission`.

> [!NOTE]
> Laravel Rust is in beta. This crate targets `laravel-rust` 0.3 and may need changes when the framework releases breaking changes.

- [Installation](#installation)
- [Configuration](#configuration)
- [Roles and permissions](#roles-and-permissions)
- [Giving them to models](#giving-them-to-models)
- [Checking](#checking)
- [Policies and abilities](#policies-and-abilities)
- [Middleware](#middleware)
- [Query scopes](#query-scopes)
- [Commands](#commands)
- [Deleting models](#deleting-models)
- [Testing](#testing)
- [Roadmap](#roadmap)

<a name="installation"></a>
## Installation

Add the crate to your application:

```shell
cargo add crenspire-permission
```

Until the crate is published on crates.io, add it from GitHub instead:

```shell
cargo add crenspire-permission --git https://github.com/crenspire/laravel-rust-permission
```

Then register its service provider in `src/app.rs`:

```rust
use laravel::Application;

Application::configure()
    .with_providers(|providers| {
        providers.add(crenspire_permission::PermissionServiceProvider);
    })
```

The provider adds a migration that creates five tables: `roles`, `permissions`, `role_has_permissions`, `model_has_roles`, and `model_has_permissions`. Run your migrations to create them:

```shell
laravel migrate
```

The tables, their columns, and the migration's name (`2026_12_03_000001_create_permission_tables`) are the same as those of the [Laravel Go package](https://github.com/crenspire/laravel-go-permission), so an application moving between the two stacks can keep its database.

<a name="configuration"></a>
## Configuration

| Variable | Default | Meaning |
| --- | --- | --- |
| `PERMISSION_KEY_TYPE` | `int` | Column type that stores your models' keys: `int`, `uuid`, or `string`. Set it before the first `migrate`. |
| `PERMISSION_WILDCARDS` | `true` | Let `posts.*` or `*` cover more specific permissions. |
| `PERMISSION_SUPER_ADMIN_ROLE` | none | A role whose holders pass every permission check. |

Any other value of `PERMISSION_KEY_TYPE` stops the application from starting, with an error that names the variable.

You may also change the settings in code. Your application's `with_config` callback runs after the package's provider, so it overrides the environment:

```rust
use crenspire_permission::PermissionConfig;

Application::configure()
    .with_config(|config, _| {
        config.section_mut::<PermissionConfig>().super_admin_role = Some("super-admin".into());
    })
```

<a name="roles-and-permissions"></a>
## Roles and permissions

Permissions are plain names. A dotted style such as `posts.update` works well with wildcards.

```rust
use crenspire_permission::{
    create_permission, create_role, delete_role, give_permission_to_role, revoke_permission_from_role,
    sync_role_permissions,
};

create_permission("posts.create").await?;
create_permission("posts.update").await?;

create_role("editor").await?;
give_permission_to_role("editor", ["posts.create", "posts.update"]).await?;

revoke_permission_from_role("editor", "posts.update").await?;
sync_role_permissions("editor", ["posts.create"]).await?;

delete_role("editor").await?;
```

`create_role` and `create_permission` return the existing row when the name is already taken, so seeders may call them every time they run. `Role` and `Permission` are ordinary models, so you may query them yourself, as in `Role::query().order_by(Role::name).get()`.

Giving a role or permission that doesn't exist fails with a `NotFound` error, which renders as a `404` when a handler returns it. To check for it, downcast the error:

```rust
use crenspire_permission::NotFound;

if let Err(error) = user.assign_role("ghost").await {
    if let Some(missing) = error.downcast_ref::<NotFound>() {
        // missing.kind is Kind::Role, and missing.names is ["ghost"]...
    }
}
```

Every function and method that takes names accepts a single name or a list: `"editor"`, `["editor", "reviewer"]`, a `Vec<String>`, or a slice.

<a name="giving-them-to-models"></a>
## Giving them to models

The `HasRoles` trait is implemented for every model, so importing it gives your `User` (or any other model) roles and permissions:

```rust
use crenspire_permission::HasRoles;

user.assign_role(["editor"]).await?;
user.remove_role("editor").await?;
user.sync_roles(["viewer"]).await?;

user.give_permission_to("reports.view").await?;
user.revoke_permission_to("reports.view").await?;
user.sync_permissions(["reports.view"]).await?;
```

Rows are keyed by the model's morph name (`user` for `User`, or the name `#[model(morph = "..")]` sets) and its key, so teams, API clients, or any other model can hold roles too.

<a name="checking"></a>
## Checking

```rust
let editor = user.has_role("editor").await?;
let staff = user.has_any_role(["admin", "editor"]).await?;
let both = user.has_all_roles(["admin", "editor"]).await?;

let can_update = user.has_permission_to("posts.update").await?;
let can_change = user.has_any_permission(["posts.update", "posts.delete"]).await?;
let can_manage = user.has_all_permissions(["posts.update", "posts.delete"]).await?;
let given = user.has_direct_permission("reports.view").await?;

let roles = user.roles().await?; // Vec<Role>
let role_names = user.role_names().await?;
let permission_names = user.permission_names().await?;
let direct = user.direct_permission_names().await?;
```

Permission checks count both the permissions given to the model directly and the permissions of its roles. With wildcards on, a granted `posts.*` covers `posts.update` and `posts.comments.delete`, `*.view` covers `posts.view`, and `*` covers everything. `crenspire_permission::matches(granted, permission)` exposes the same rule. A holder of the super admin role passes every permission check. Role checks compare names exactly.

<a name="policies-and-abilities"></a>
## Policies and abilities

The functions in `crenspire_permission::abilities` have the shape of async policy methods, so Laravel's `can` and `authorize` take them like your own policies' methods, on a user, on `Auth`, or on the `Request`:

```rust
use crenspire_permission::abilities;
use laravel::prelude::*;

pub async fn update(user: Authenticated<User>) -> laravel::Result<Redirect> {
    user.authorize(abilities::can, "posts.update").await?;

    // ...
}

let can_delete = user.can(abilities::can_any, &["posts.delete", "posts.delete-any"]).await?;
let is_admin = request.can(abilities::is_role, "admin").await?;
let is_staff = user.can(abilities::is_any_role, &["admin", "editor"]).await?;
```

A denied check responds with a `403`, as a policy that returns `false` does. To let a permission override one of your own policies, check it inside an async policy method:

```rust
use crenspire_permission::HasRoles;
use laravel::auth::policy;

#[policy]
impl PostPolicy {
    pub async fn update(user: &User, post: &Post) -> laravel::Result<bool> {
        Ok(user.id == post.user_id || user.has_permission_to("posts.update-any").await?)
    }
}
```

<a name="middleware"></a>
## Middleware

Protect routes with `RequireRole` or `RequirePermission`. Each lets a user through when they hold at least one of the names you list. Guests get a `401`, and other users a `403`:

```rust
use crenspire_permission::{RequirePermission, RequireRole};

route.middleware(RequireRole::<User>::new("admin")).group(|route| {
    route.get("/admin", admin::dashboard);
});

route
    .get("/reports", reports::index)
    .middleware(RequirePermission::<User>::new(["reports.view", "reports.export"]));
```

The middleware reads the logged-in user, so attach it to routes or the `web` group, where it runs after the session starts. To send guests to the login page rather than give them a `401`, put `Authenticate` first: `.middleware((Authenticate, RequireRole::<User>::new("admin")))`.

<a name="query-scopes"></a>
## Query scopes

```rust
use crenspire_permission::{with_permission, with_role, without_permission, without_role};

let editors = User::query().scope(with_role("editor")).get().await?;
let others = User::query().scope(without_role("editor")).get().await?;
let viewers = User::query().scope(with_permission("reports.view")).get().await?;
let rest = User::query().scope(without_permission("reports.view")).get().await?;
```

The scopes match on the model's key and compare permission names exactly. They don't apply wildcards or the super admin role.

<a name="commands"></a>
## Commands

```shell
laravel permission:create-permission posts.create posts.update
laravel permission:create-role editor posts.create posts.update
laravel permission:show
```

`permission:create-role` creates any permissions you list that don't exist yet.

<a name="deleting-models"></a>
## Deleting models

The pivot tables can't hold a foreign key to every model type, so remove a model's roles and permissions when you delete it, for example from the model's `deleting` hook:

```rust
user.forget_roles_and_permissions().await?;
```

<a name="testing"></a>
## Testing

```shell
cargo test
```

The tests use an in-memory SQLite database, so they need no services.

<a name="roadmap"></a>
## Roadmap

- Caching each model's permissions, with invalidation when roles change
- Teams (roles scoped to a team or tenant)
- Guards, for applications with more than one user type
- Helpers for sharing roles and permissions with views and Inertia pages

## More packages

This package is one of crenspire's community packages for Laravel Rust. See them all at [github.com/crenspire](https://github.com/crenspire).

## License

MIT
