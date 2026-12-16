mod common;

use crenspire_permission::{Role, role_permissions};
use laravel::testing::prelude::*;

#[laravel::test(app = common::create)]
async fn create_role_creates_the_role_and_its_permissions(app: Application) -> laravel::Result<()> {
    app.command("permission:create-role editor posts.create posts.update")
        .await
        .assert_successful()
        .assert_error_output_contains("Role editor is ready.");

    assert_eq!(role_permissions("editor").await?, ["posts.create", "posts.update"]);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn create_permission_creates_each_permission(app: Application) {
    app.command("permission:create-permission reports.view reports.export")
        .await
        .assert_successful();

    app.assert_database_count("permissions", 2).await;
    app.assert_database_has("permissions", json!({ "name": "reports.export" }))
        .await;
}

#[laravel::test(app = common::create)]
async fn show_lists_roles_and_their_permissions(app: Application) -> laravel::Result<()> {
    app.command("permission:show")
        .await
        .assert_successful()
        .assert_error_output_contains("There are no roles yet.");

    app.command("permission:create-role editor posts.update")
        .await
        .assert_successful();

    app.command("permission:show")
        .await
        .assert_successful()
        .assert_output_contains("editor")
        .assert_output_contains("posts.update");

    assert_eq!(Role::all().await?.len(), 1);

    Ok(())
}
