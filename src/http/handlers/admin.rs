use laravel::auth::Auth;
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::Valid;
use serde::Serialize;

use crate::http::handlers::surat::punya_izin;
use crate::models::User;

#[derive(Serialize)]
struct Baris {
    id: i64,
    name: String,
    email: String,
    role: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UserBaru {
    #[validate(required, max_length(100))]
    name: String,
    #[validate(required, email)]
    email: String,
    #[validate(required, min_length(8))]
    password: Password,
    #[validate(required, one_of(["admin", "staf", "viewer"]))]
    role: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UbahRole {
    user_id: i64,
    #[validate(required, one_of(["admin", "staf", "viewer"]))]
    role: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UbahIzin {
    #[validate(required, one_of(["admin", "staf", "viewer"]))]
    role: String,
    #[validate(required, one_of(["surat.lihat", "surat.buat", "user.kelola"]))]
    izin: String,
    aktif: bool,
}

async fn hanya_admin(auth: Auth<User>) -> laravel::Result<()> {
    laravel::abort_unless(punya_izin(auth, "user.kelola").await?, 403)?;
    Ok(())
}

async fn pasang_role(user_id: i64, role: &str) -> laravel::Result<()> {
    db::transaction(async |tx| {
        db::query!(tx, "DELETE FROM user_has_roles WHERE user_id = {user_id}")
            .delete()
            .await?;
        db::query!(
            tx,
            "INSERT INTO user_has_roles (user_id, role_id)
             SELECT {user_id}, id FROM roles WHERE name = {role}"
        )
        .insert()
        .await?;
        Ok(())
    })
    .await?;
    Ok(())
}

pub async fn index(auth: Auth<User>) -> laravel::Result<Page> {
    hanya_admin(auth).await?;

    let mut users = Vec::new();
    for r in db::query!(
        "SELECT u.id, u.name, u.email, COALESCE(r.name, '-') AS role
         FROM users u
         LEFT JOIN user_has_roles ur ON ur.user_id = u.id
         LEFT JOIN roles r ON r.id = ur.role_id
         ORDER BY u.id"
    )
    .select()
    .await?
    {
        users.push(Baris {
            id: r.try_get("id")?,
            name: r.try_get("name")?,
            email: r.try_get("email")?,
            role: r.try_get("role")?,
        });
    }

    let mut izin: Vec<String> = Vec::new();
    for r in db::query!(
        "SELECT r.name || ':' || p.name AS kunci FROM role_has_permissions rp
         JOIN roles r ON r.id = rp.role_id
         JOIN permissions p ON p.id = rp.permission_id"
    )
    .select()
    .await?
    {
        izin.push(r.try_get("kunci")?);
    }

    Ok(inertia::render("Admin/Index", props! { users, izin }))
}

pub async fn store(auth: Auth<User>, Valid(form): Valid<UserBaru>) -> laravel::Result<Redirect> {
    hanya_admin(auth).await?;

    // create! otomatis meng-hash password
    let user = create!(User { name: &form.name, email: &form.email, password: &form.password }).await?;
    pasang_role(user.id as i64, &form.role).await?;

    Ok(Redirect::to("/admin"))
}

pub async fn ubah_role(
    auth: Auth<User>,
    saya: Auth<User>,
    Valid(form): Valid<UbahRole>,
) -> laravel::Result<Redirect> {
    hanya_admin(auth).await?;

    // cegah admin mencabut aksesnya sendiri
    let saya = saya.user().await?;
    laravel::abort_unless(saya.is_some_and(|u| u.id as i64 != form.user_id), 403)?;

    pasang_role(form.user_id, &form.role).await?;
    Ok(Redirect::to("/admin"))
}

pub async fn ubah_izin(auth: Auth<User>, Valid(form): Valid<UbahIzin>) -> laravel::Result<Redirect> {
    hanya_admin(auth).await?;
    laravel::abort_unless(!(form.role == "admin" && form.izin == "user.kelola"), 403)?;

    if form.aktif {
        db::query!(
            "INSERT INTO role_has_permissions (role_id, permission_id)
             SELECT r.id, p.id FROM roles r CROSS JOIN permissions p
             WHERE r.name = {form.role} AND p.name = {form.izin}
             ON CONFLICT DO NOTHING"
        )
        .insert()
        .await?;
    } else {
        db::query!(
            "DELETE FROM role_has_permissions
             WHERE role_id = (SELECT id FROM roles WHERE name = {form.role})
               AND permission_id = (SELECT id FROM permissions WHERE name = {form.izin})"
        )
        .delete()
        .await?;
    }

    Ok(Redirect::to("/admin"))
}