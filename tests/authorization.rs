mod common;

use common::{User, user};
use crenspire_permission::{HasRoles, PermissionConfig, abilities, create_permission, create_role};
use laravel::auth::policy;
use laravel::testing::prelude::*;

fn without_wildcards() -> Application {
    common::configure().with_env("PERMISSION_WILDCARDS", "false").create()
}

fn with_super_admin() -> Application {
    common::configure()
        .with_env("PERMISSION_SUPER_ADMIN_ROLE", "super-admin")
        .create()
}

fn with_super_admin_in_code() -> Application {
    common::configure()
        .with_config(|config, _| {
            config.section_mut::<PermissionConfig>().super_admin_role = Some("root".to_owned());
        })
        .create()
}

/// A post's author, for the policy below.
struct Author(i64);

struct PostPolicy;

#[policy]
impl PostPolicy {
    pub async fn delete(user: &User, author: &Author) -> laravel::Result<bool> {
        Ok(user.id == author.0 || user.has_permission_to("posts.delete-any").await?)
    }
}

#[laravel::test(app = common::create)]
async fn wildcard_permissions_cover_specific_ones(_app: Application) -> laravel::Result<()> {
    let ada = user("Ada").await?;
    create_permission("posts.*").await?;
    ada.give_permission_to("posts.*").await?;

    assert!(ada.has_permission_to("posts.update").await?);
    assert!(
        ada.has_all_permissions(["posts.update", "posts.comments.delete"])
            .await?
    );
    assert!(!ada.has_permission_to("users.update").await?);

    Ok(())
}

#[laravel::test(app = without_wildcards)]
async fn wildcards_can_be_turned_off(_app: Application) -> laravel::Result<()> {
    let ada = user("Ada").await?;
    create_permission("posts.*").await?;
    ada.give_permission_to("posts.*").await?;

    assert!(!ada.has_permission_to("posts.update").await?);
    assert!(ada.has_permission_to("posts.*").await?);

    Ok(())
}

#[laravel::test(app = with_super_admin)]
async fn the_super_admin_role_passes_every_check(_app: Application) -> laravel::Result<()> {
    let ada = user("Ada").await?;
    let grace = user("Grace").await?;
    create_role("super-admin").await?;
    ada.assign_role("super-admin").await?;

    assert!(ada.has_all_permissions(["anything.at.all", "billing.refund"]).await?);
    assert!(!grace.has_permission_to("billing.refund").await?);

    Ok(())
}

#[laravel::test(app = with_super_admin_in_code)]
async fn the_super_admin_role_can_be_set_in_code(_app: Application) -> laravel::Result<()> {
    let ada = user("Ada").await?;
    create_role("root").await?;
    ada.assign_role("root").await?;

    assert!(ada.has_permission_to("billing.refund").await?);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn abilities_work_with_can_and_authorize(_app: Application) -> laravel::Result<()> {
    let ada = user("Ada").await?;
    let grace = user("Grace").await?;
    create_role("editor").await?;
    create_permission("posts.update").await?;
    crenspire_permission::give_permission_to_role("editor", "posts.update").await?;
    ada.assign_role("editor").await?;

    assert!(ada.can(abilities::can, "posts.update").await?);
    assert!(!grace.can(abilities::can, "posts.update").await?);
    assert!(
        ada.can(abilities::can_any, &["posts.delete", "posts.update"][..])
            .await?
    );
    assert!(ada.can(abilities::is_role, "editor").await?);
    assert!(!ada.can(abilities::is_any_role, &["admin", "owner"]).await?);

    ada.authorize(abilities::can, "posts.update").await?;
    let denied = grace
        .authorize(abilities::can, "posts.update")
        .await
        .expect_err("Grace may not update posts");
    assert_eq!(denied.status(), 403);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_permission_can_override_a_policy(_app: Application) -> laravel::Result<()> {
    let ada = user("Ada").await?;
    let grace = user("Grace").await?;
    let moderator = user("Moderator").await?;
    create_permission("posts.delete-any").await?;
    moderator.give_permission_to("posts.delete-any").await?;
    let post = Author(ada.id);

    assert!(ada.can(PostPolicy::delete, &post).await?);
    assert!(!grace.can(PostPolicy::delete, &post).await?);
    assert!(moderator.can(PostPolicy::delete, &post).await?);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn the_middleware_checks_roles_and_permissions(app: Application) -> laravel::Result<()> {
    let admin = user("Ada").await?;
    let other = user("Grace").await?;
    create_role("admin").await?;
    create_permission("reports.view").await?;
    crenspire_permission::give_permission_to_role("admin", "reports.view").await?;
    admin.assign_role("admin").await?;

    app.get("/admin").await.assert_unauthorized();
    app.get("/admin").acting_as(&other).await.assert_forbidden();
    app.get("/admin").acting_as(&admin).await.assert_ok();

    app.get("/reports").await.assert_unauthorized();
    app.get("/reports").acting_as(&other).await.assert_forbidden();
    app.get("/reports").acting_as(&admin).await.assert_ok();

    Ok(())
}
