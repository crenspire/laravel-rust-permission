mod common;

use common::{User, user};
use crenspire_permission::{
    HasRoles, Kind, NotFound, create_permission, create_role, delete_permission, delete_role, give_permission_to_role,
    revoke_permission_from_role, role_permissions, sync_role_permissions,
};
use laravel::testing::prelude::*;

async fn permissions(names: &[&str]) -> laravel::Result<()> {
    for name in names {
        create_permission(name).await?;
    }

    Ok(())
}

#[laravel::test(app = common::create)]
async fn roles_grant_their_permissions(app: Application) -> laravel::Result<()> {
    let ada = user("Ada").await?;
    create_role("editor").await?;
    permissions(&["posts.create", "posts.update", "posts.delete"]).await?;
    give_permission_to_role("editor", ["posts.create", "posts.update"]).await?;

    ada.assign_role(["editor"]).await?;

    assert!(ada.has_role("editor").await?);
    assert!(ada.has_permission_to("posts.update").await?);
    assert!(!ada.has_permission_to("posts.delete").await?);
    assert_eq!(ada.role_names().await?, ["editor"]);
    assert_eq!(ada.permission_names().await?, ["posts.create", "posts.update"]);
    assert_eq!(ada.roles().await?.len(), 1);
    app.assert_database_has("model_has_roles", json!({ "model_type": "user", "model_id": ada.id }))
        .await;

    Ok(())
}

#[laravel::test(app = common::create)]
async fn creating_twice_returns_the_same_row(_app: Application) -> laravel::Result<()> {
    let first = create_role("editor").await?;
    let second = create_role("editor").await?;

    assert_eq!(first.id, second.id);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn direct_permissions_can_be_given_and_revoked(_app: Application) -> laravel::Result<()> {
    let ada = user("Ada").await?;
    permissions(&["reports.view"]).await?;

    ada.give_permission_to("reports.view").await?;
    assert!(ada.has_permission_to("reports.view").await?);
    assert!(ada.has_direct_permission("reports.view").await?);

    ada.revoke_permission_to("reports.view").await?;
    assert!(!ada.has_permission_to("reports.view").await?);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn syncing_roles_replaces_them(_app: Application) -> laravel::Result<()> {
    let ada = user("Ada").await?;
    for name in ["admin", "editor", "viewer"] {
        create_role(name).await?;
    }

    ada.assign_role(["admin", "editor"]).await?;
    assert!(ada.has_all_roles(["admin", "editor"]).await?);

    ada.sync_roles("viewer").await?;
    assert_eq!(ada.role_names().await?, ["viewer"]);

    ada.remove_role("viewer").await?;
    assert!(!ada.has_any_role(["admin", "editor", "viewer"]).await?);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn syncing_permissions_replaces_the_direct_ones(_app: Application) -> laravel::Result<()> {
    let ada = user("Ada").await?;
    permissions(&["posts.create", "posts.update"]).await?;

    ada.give_permission_to(["posts.create", "posts.update"]).await?;
    ada.sync_permissions(["posts.update"]).await?;

    assert_eq!(ada.direct_permission_names().await?, ["posts.update"]);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn roles_dont_leak_between_models(_app: Application) -> laravel::Result<()> {
    let ada = user("Ada").await?;
    let grace = user("Grace").await?;
    create_role("admin").await?;

    ada.assign_role("admin").await?;

    assert!(!grace.has_role("admin").await?);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn unknown_names_are_not_found_errors(_app: Application) -> laravel::Result<()> {
    let ada = user("Ada").await?;
    create_role("editor").await?;

    let error = ada
        .assign_role(["editor", "ghost"])
        .await
        .expect_err("assigning a missing role should fail");

    let missing = error
        .downcast_ref::<NotFound>()
        .expect("the error should be a NotFound");
    assert_eq!(missing.kind, Kind::Role);
    assert_eq!(missing.names, ["ghost"]);
    assert_eq!(error.status(), 404);
    assert!(
        !ada.has_role("editor").await?,
        "nothing is assigned when a name is missing"
    );

    Ok(())
}

#[laravel::test(app = common::create)]
async fn role_permissions_can_be_revoked_and_synced(_app: Application) -> laravel::Result<()> {
    create_role("editor").await?;
    permissions(&["posts.create", "posts.update", "posts.delete"]).await?;

    give_permission_to_role("editor", ["posts.create", "posts.update"]).await?;
    revoke_permission_from_role("editor", "posts.update").await?;
    assert_eq!(role_permissions("editor").await?, ["posts.create"]);

    sync_role_permissions("editor", ["posts.delete", "posts.update"]).await?;
    assert_eq!(role_permissions("editor").await?, ["posts.delete", "posts.update"]);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn deleting_a_role_takes_it_away(app: Application) -> laravel::Result<()> {
    let ada = user("Ada").await?;
    create_role("editor").await?;
    ada.assign_role("editor").await?;

    delete_role("editor").await?;

    assert!(!ada.has_role("editor").await?);
    app.assert_database_missing("roles", json!({ "name": "editor" })).await;
    app.assert_database_empty("model_has_roles").await;

    Ok(())
}

#[laravel::test(app = common::create)]
async fn deleting_a_permission_takes_it_away(app: Application) -> laravel::Result<()> {
    let ada = user("Ada").await?;
    create_role("editor").await?;
    permissions(&["posts.update"]).await?;
    give_permission_to_role("editor", "posts.update").await?;
    ada.give_permission_to("posts.update").await?;

    delete_permission("posts.update").await?;

    assert!(!ada.has_permission_to("posts.update").await?);
    app.assert_database_empty("role_has_permissions").await;
    app.assert_database_empty("model_has_permissions").await;

    Ok(())
}

#[laravel::test(app = common::create)]
async fn forgetting_a_model_removes_its_rows(app: Application) -> laravel::Result<()> {
    let ada: User = user("Ada").await?;
    create_role("editor").await?;
    permissions(&["reports.view"]).await?;
    ada.assign_role("editor").await?;
    ada.give_permission_to("reports.view").await?;

    ada.forget_roles_and_permissions().await?;

    app.assert_database_empty("model_has_roles").await;
    app.assert_database_empty("model_has_permissions").await;

    Ok(())
}
