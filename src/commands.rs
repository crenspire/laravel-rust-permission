//! The `permission:*` console commands.

use laravel::console::{Console, command};

use crate::roles;

/// Create a role, and grant it the permissions you list, creating any that don't exist yet.
#[command("permission:create-role")]
pub async fn create_role(
    /// The role's name.
    name: String,
    /// Permissions to grant the role.
    permissions: Vec<String>,
    console: &mut Console,
) -> laravel::Result<()> {
    roles::create_role(&name).await?;
    for permission in &permissions {
        roles::create_permission(permission).await?;
    }
    roles::give_permission_to_role(&name, &permissions).await?;

    console.success(format!("Role {name} is ready."));

    Ok(())
}

/// Create one or more permissions.
#[command("permission:create-permission")]
pub async fn create_permission(
    /// The permissions' names.
    #[arg(required = true)]
    names: Vec<String>,
    console: &mut Console,
) -> laravel::Result<()> {
    for name in &names {
        roles::create_permission(name).await?;
    }

    console.success(format!("Created {}.", names.join(", ")));

    Ok(())
}

/// List the roles and the permissions each grants.
#[command("permission:show")]
pub async fn show(console: &mut Console) -> laravel::Result<()> {
    let all = roles::all_roles().await?;
    if all.is_empty() {
        console.info("There are no roles yet. Create one with permission:create-role.");

        return Ok(());
    }

    let mut rows = Vec::with_capacity(all.len());
    for role in all {
        let permissions = roles::role_permissions(&role.name).await?;
        rows.push([role.name, permissions.join(", ")]);
    }
    console.table(["Role", "Permissions"], rows);

    Ok(())
}
