mod common;

use crenspire_permission::{KeyType, PermissionConfig};
use laravel::testing::prelude::*;

#[laravel::test(app = common::create)]
async fn the_defaults_come_from_the_environment(app: Application) {
    let config = app.config().section::<PermissionConfig>();

    assert_eq!(config.key_type, KeyType::Int);
    assert!(config.wildcards);
    assert_eq!(config.super_admin_role(), None);
}

#[test]
fn an_unknown_key_type_stops_the_application() {
    let error = common::configure()
        .with_env("PERMISSION_KEY_TYPE", "bigint")
        .try_create()
        .err()
        .expect("an unknown key type should stop the application");

    assert!(error.to_string().contains("PERMISSION_KEY_TYPE"), "got {error}");
}
