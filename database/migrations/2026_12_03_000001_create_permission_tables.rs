use laravel::db::Transaction;
use laravel::db::schema::Blueprint;

use crate::{KeyType, PermissionConfig};

/// Creates the tables that store roles and permissions. The name and the tables match the Go
/// package's migration, so both stacks can share one database.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    let key_type = laravel::config().section::<PermissionConfig>().key_type;

    tx.schema()
        .create("permissions", |table| {
            table.id();
            table.string("name").unique();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("roles", |table| {
            table.id();
            table.string("name").unique();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("role_has_permissions", |table| {
            table.foreign_id("permission_id").constrained().cascade_on_delete();
            table.foreign_id("role_id").constrained().cascade_on_delete();
            table.primary(["permission_id", "role_id"]);
            table.index("role_id");
        })
        .await?;

    tx.schema()
        .create("model_has_roles", |table| {
            table.foreign_id("role_id").constrained().cascade_on_delete();
            table.string("model_type");
            model_key(table, key_type);
            table.primary(["role_id", "model_type", "model_id"]);
            table.index(["model_id", "model_type"]);
        })
        .await?;

    tx.schema()
        .create("model_has_permissions", |table| {
            table.foreign_id("permission_id").constrained().cascade_on_delete();
            table.string("model_type");
            model_key(table, key_type);
            table.primary(["permission_id", "model_type", "model_id"]);
            table.index(["model_id", "model_type"]);
        })
        .await
}

/// Adds the `model_id` column, in the type of the keys of the models that hold roles.
fn model_key(table: &mut Blueprint, key_type: KeyType) {
    match key_type {
        KeyType::Int => table.big_integer("model_id"),
        KeyType::Uuid => table.uuid("model_id"),
        KeyType::String => table.string("model_id"),
    };
}
