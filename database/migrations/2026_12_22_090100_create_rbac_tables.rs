use laravel::db;
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("roles", |table| {
            table.id();
            table.string("name").unique();
        })
        .await?;

    tx.schema()
        .create("permissions", |table| {
            table.id();
            table.string("name").unique();
        })
        .await?;

    tx.schema()
        .create("role_has_permissions", |table| {
            table.foreign_id("role_id").constrained().cascade_on_delete();
            table.foreign_id("permission_id").constrained().cascade_on_delete();
            table.unique(["role_id", "permission_id"]);
        })
        .await?;

    tx.schema()
        .create("user_has_roles", |table| {
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("role_id").constrained().cascade_on_delete();
            table.unique(["user_id", "role_id"]);
        })
        .await?;

    // data awal (seperti seeder Spatie)
    db::query!(tx, "INSERT INTO roles (name) VALUES ('admin'), ('staf'), ('viewer')")
        .insert()
        .await?;

    db::query!(
        tx,
        "INSERT INTO permissions (name) VALUES ('surat.lihat'), ('surat.buat'), ('user.kelola')"
    )
    .insert()
    .await?;

    // admin: semua izin, staf: lihat + buat, viewer: lihat
    db::query!(
        tx,
        "INSERT INTO role_has_permissions (role_id, permission_id)
         SELECT r.id, p.id FROM roles r CROSS JOIN permissions p
         WHERE r.name = 'admin'
            OR (r.name = 'staf' AND p.name IN ('surat.lihat', 'surat.buat'))
            OR (r.name = 'viewer' AND p.name = 'surat.lihat')"
    )
    .insert()
    .await?;

    db::query!(
        tx,
        "INSERT INTO user_has_roles (user_id, role_id)
         SELECT u.id, r.id FROM users u CROSS JOIN roles r
         WHERE u.email = 'test@example.com' AND r.name = 'admin'"
    )
    .insert()
    .await?;

    Ok(())
}