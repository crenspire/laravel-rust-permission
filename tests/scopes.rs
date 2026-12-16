mod common;

use common::{User, user};
use crenspire_permission::{
    HasRoles, create_permission, create_role, give_permission_to_role, with_permission, with_role, without_permission,
    without_role,
};
use laravel::testing::prelude::*;

fn names(users: &[User]) -> Vec<&str> {
    let mut names: Vec<&str> = users.iter().map(|user| user.name.as_str()).collect();
    names.sort_unstable();
    names
}

#[laravel::test(app = common::create)]
async fn the_role_scopes_find_holders(_app: Application) -> laravel::Result<()> {
    let ada = user("Ada").await?;
    user("Grace").await?;
    create_role("admin").await?;
    ada.assign_role("admin").await?;

    let admins = User::query().scope(with_role("admin")).get().await?;
    let others = User::query().scope(without_role("admin")).get().await?;

    assert_eq!(names(&admins), ["Ada"]);
    assert_eq!(names(&others), ["Grace"]);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn the_permission_scopes_count_direct_and_role_permissions(_app: Application) -> laravel::Result<()> {
    let ada = user("Ada").await?;
    let grace = user("Grace").await?;
    user("Linus").await?;
    create_role("analyst").await?;
    create_permission("reports.view").await?;
    give_permission_to_role("analyst", "reports.view").await?;
    ada.assign_role("analyst").await?;
    grace.give_permission_to("reports.view").await?;

    let viewers = User::query().scope(with_permission("reports.view")).get().await?;
    let others = User::query().scope(without_permission("reports.view")).get().await?;

    assert_eq!(names(&viewers), ["Ada", "Grace"]);
    assert_eq!(names(&others), ["Linus"]);

    Ok(())
}
